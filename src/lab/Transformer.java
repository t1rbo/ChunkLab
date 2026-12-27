package lab;

import net.minecraft.launchwrapper.IClassTransformer;
import org.objectweb.asm.*;
import org.objectweb.asm.tree.*;

public final class Transformer implements IClassTransformer {
    private static final String CHUNK = "net.minecraft.client.renderer.chunk.";
    private static final String HOOKS = "lab/Stats";

    public byte[] transform(String name, String target, byte[] bytes) {
        if (bytes == null) return null;
        boolean rebuild = (CHUNK + "RenderChunk").equals(target);
        boolean upload = (CHUNK + "ChunkRenderDispatcher").equals(target);
        boolean buffer = "net.minecraft.client.renderer.BufferBuilder".equals(target);
        boolean graph = (CHUNK + "VisGraph").equals(target);
        boolean frustum = "net.minecraft.client.renderer.culling.ClippingHelper".equals(target)
                && Boolean.getBoolean("chunklab.frustum");
        boolean lazy = "net.minecraft.client.renderer.vertex.VertexBuffer".equals(target)
                && Boolean.getBoolean("chunklab.lazy");
        boolean adaptive = Adaptive.TARGET > 0 && FpsHooks.supports(target);
        if (!rebuild && !upload && !buffer && !graph && !frustum && !lazy && !adaptive) return bytes;
        try {
            ClassReader reader = new ClassReader(bytes);
            ClassNode node = new ClassNode();
            reader.accept(node, 0);
            int changes = 0;
            if (adaptive && FpsHooks.install(node,target)) changes++;
            if (frustum && RenderOptions.frustum(node)) changes++;
            if (lazy && RenderOptions.lazyBuffers(node)) changes++;
            for (MethodNode method : node.methods) {
                String id = method.name;
                if (graph && (id.equals("func_178607_a") || id.equals("computeVisibility"))
                        && method.desc.startsWith("()L")) {
                    for (FieldNode field : node.fields) {
                        if (field.desc.equals("Ljava/util/BitSet;") && (field.access & Opcodes.ACC_STATIC) == 0) {
                            addVisibility(node, method, field);
                            changes++;
                        }
                    }
                }
                if (rebuild && (id.equals("func_178581_b") || id.equals("rebuildChunk"))
                        && method.desc.startsWith("(FFF") && method.desc.endsWith(";)V")) {
                    time(method, "Rebuild");
                    changes++;
                }
                if (upload && (id.equals("func_178506_a") || id.equals("uploadVertexBuffer")
                        || id.equals("func_178510_a") || id.equals("uploadDisplayList"))
                        && method.desc.endsWith(")V")) {
                    time(method, "Upload");
                    changes++;
                }
                if (buffer && (id.equals("func_178981_a") || id.equals("addVertexData"))
                        && method.desc.equals("([I)V")) {
                    for (AbstractInsnNode insn : method.instructions.toArray()) {
                        if (!(insn instanceof MethodInsnNode)) continue;
                        MethodInsnNode call = (MethodInsnNode) insn;
                        if (call.owner.equals("java/nio/IntBuffer") && call.name.equals("put")
                                && call.desc.equals("([I)Ljava/nio/IntBuffer;")) {
                            method.instructions.set(call, new MethodInsnNode(Opcodes.INVOKESTATIC,
                                HOOKS, "put", "(Ljava/nio/IntBuffer;[I)Ljava/nio/IntBuffer;", false));
                            changes++;
                        }
                    }
                }
            }
            if (changes != (upload ? 2 : 1)) {
                System.err.println("[ChunkLab] Unsupported hooks: " + target + " count=" + changes);
                return bytes;
            }
            ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_MAXS);
            node.accept(writer);
            System.out.println("[ChunkLab] Installed " + changes + " hooks in " + target);
            return writer.toByteArray();
        } catch (RuntimeException ex) {
            ex.printStackTrace();
            System.err.println("[ChunkLab] Skipped " + target + " " + ex);
            return bytes;
        }
    }

    private static void addVisibility(ClassNode node, MethodNode method, FieldNode field) {
        InsnList code = new InsnList();
        Type result = Type.getReturnType(method.desc);
        LabelNode fallback = new LabelNode();
        code.add(new VarInsnNode(Opcodes.ALOAD, 0));
        code.add(new FieldInsnNode(Opcodes.GETFIELD, node.name, field.name, field.desc));
        code.add(new LdcInsnNode(result));
        code.add(new MethodInsnNode(Opcodes.INVOKESTATIC, HOOKS, "compute",
                "(Ljava/util/BitSet;Ljava/lang/Class;)Ljava/lang/Object;", false));
        code.add(new InsnNode(Opcodes.DUP));
        code.add(new JumpInsnNode(Opcodes.IFNULL, fallback));
        code.add(new TypeInsnNode(Opcodes.CHECKCAST, result.getInternalName()));
        code.add(new InsnNode(Opcodes.ARETURN));
        code.add(fallback);
        code.add(new FrameNode(Opcodes.F_SAME1, 0, null, 1, new Object[]{"java/lang/Object"}));
        code.add(new InsnNode(Opcodes.POP));
        method.instructions.insert(code);
    }

    private static MethodInsnNode hook(String name) {
        return new MethodInsnNode(Opcodes.INVOKESTATIC, HOOKS, name, "()V", false);
    }

    private static void time(MethodNode method, String kind) {
        LabelNode start = new LabelNode();
        LabelNode end = new LabelNode();
        LabelNode handler = new LabelNode();
        for (AbstractInsnNode insn : method.instructions.toArray()) {
            if (insn.getOpcode() == Opcodes.RETURN)
                method.instructions.insertBefore(insn, hook("end" + kind));
        }
        method.instructions.insert(start);
        method.instructions.insert(hook("begin" + kind));
        method.instructions.add(end);
        method.instructions.add(handler);
        method.instructions.add(new FrameNode(Opcodes.F_FULL, 0, new Object[0], 1,
                new Object[]{"java/lang/Throwable"}));
        method.instructions.add(hook("abort" + kind));
        method.instructions.add(new InsnNode(Opcodes.ATHROW));
        if (method.tryCatchBlocks == null) method.tryCatchBlocks = new java.util.ArrayList<>();
        method.tryCatchBlocks.add(new TryCatchBlockNode(start, end, handler, null));
    }
}



