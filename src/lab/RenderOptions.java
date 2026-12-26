package lab;

import org.objectweb.asm.Opcodes;
import org.objectweb.asm.tree.*;

public final class RenderOptions implements Opcodes {
    private RenderOptions() {}

    // A box is outside a plane when even its farthest corner is outside.
    public static boolean visible(float[][] planes, double minX, double minY, double minZ,
                                  double maxX, double maxY, double maxZ) {
        for (int i = 0; i < 6; i++) {
            float[] p = planes[i];
            double x = p[0] < 0 ? minX : maxX;
            double y = p[1] < 0 ? minY : maxY;
            double z = p[2] < 0 ? minZ : maxZ;
            if (p[0]*x + p[1]*y + p[2]*z + p[3] <= 0) return false;
        }
        return true;
    }

    static boolean frustum(ClassNode type) {
        for (MethodNode method : type.methods) {
            if (!method.name.equals("func_78553_b") && !method.name.equals("isBoxInFrustum")) continue;
            if (!method.desc.equals("(DDDDDD)Z")) continue;
            FieldInsnNode planes = null;
            int tests = 0;
            for (AbstractInsnNode insn : method.instructions.toArray()) {
                if (insn instanceof FieldInsnNode) {
                    FieldInsnNode field = (FieldInsnNode) insn;
                    if (field.owner.equals(type.name) && field.desc.equals("[[F")) planes = field;
                }
                if (insn instanceof MethodInsnNode) {
                    MethodInsnNode call = (MethodInsnNode) insn;
                    if (!call.owner.equals(type.name) || !call.desc.equals("([FDDD)D")) return false;
                    tests++;
                }
            }
            if (planes == null || tests != 8 || !method.tryCatchBlocks.isEmpty()) return false;
            method.instructions.clear();
            method.localVariables.clear();
            method.instructions.add(new VarInsnNode(ALOAD,0));
            method.instructions.add(new FieldInsnNode(GETFIELD,type.name,planes.name,planes.desc));
            for (int slot=1; slot<=11; slot+=2) method.instructions.add(new VarInsnNode(DLOAD,slot));
            method.instructions.add(new MethodInsnNode(INVOKESTATIC,"lab/RenderOptions",
                    "visible","([[FDDDDDD)Z",false));
            method.instructions.add(new InsnNode(IRETURN));
            return true;
        }
        return false;
    }

    static boolean lazyBuffers(ClassNode type) {
        MethodNode constructor = null;
        MethodNode bind = null;
        MethodInsnNode generate = null;
        for (MethodNode method : type.methods) {
            if ((method.name.equals("func_177359_a") || method.name.equals("bindBuffer"))
                    && method.desc.equals("()V")) bind = method;
            if (!method.name.equals("<init>")) continue;
            for (AbstractInsnNode insn : method.instructions.toArray()) {
                if (!(insn instanceof MethodInsnNode)) continue;
                MethodInsnNode call = (MethodInsnNode) insn;
                if (call.getOpcode() == INVOKESTATIC && call.desc.equals("()I")
                        && (call.name.equals("func_176073_e") || call.name.equals("glGenBuffers"))) {
                    if (generate != null) return false;
                    constructor = method;
                    generate = call;
                }
            }
        }
        if (bind == null || generate == null || !(generate.getNext() instanceof FieldInsnNode)) return false;
        FieldInsnNode id = (FieldInsnNode) generate.getNext();
        if (id.getOpcode()!=PUTFIELD || !id.owner.equals(type.name) || !id.desc.equals("I")) return false;
        // Vanilla deletion ignores negative IDs and reserves -1 for deleted buffers.
        constructor.instructions.set(generate, new IntInsnNode(BIPUSH,-2));
        InsnList code = new InsnList();
        LabelNode ready = new LabelNode();
        code.add(new VarInsnNode(ALOAD,0));
        code.add(new FieldInsnNode(GETFIELD,type.name,id.name,"I"));
        code.add(new IntInsnNode(BIPUSH,-2));
        code.add(new JumpInsnNode(IF_ICMPNE,ready));
        code.add(new VarInsnNode(ALOAD,0));
        code.add(generate);
        code.add(new FieldInsnNode(PUTFIELD,type.name,id.name,"I"));
        code.add(ready);
        code.add(new FrameNode(F_SAME,0,null,0,null));
        bind.instructions.insert(code);
        return true;
    }
}
