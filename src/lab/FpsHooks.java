package lab;

import org.objectweb.asm.Opcodes;
import org.objectweb.asm.tree.*;

final class FpsHooks implements Opcodes {
    private static final String CLIENT = "net.minecraft.client.Minecraft";
    private static final String SETTINGS = "net/minecraft/client/settings/GameSettings";
    private static final String CORE = "lab/Adaptive";

    static boolean supports(String target) {
        return CLIENT.equals(target) || "net.minecraft.client.renderer.RenderGlobal".equals(target)
                || "net.minecraft.client.renderer.EntityRenderer".equals(target)
                || "net.minecraft.client.renderer.entity.Render".equals(target);
    }

    private static boolean load(ClassNode owner, InsnList code, String srg, String mcp, String desc) {
        for (FieldNode field : owner.fields) {
            if ((!srg.equals(field.name) && !mcp.equals(field.name)) || !field.desc.startsWith(desc)
                    || (field.access & ACC_STATIC) != 0) continue;
            code.add(new VarInsnNode(ALOAD, 0));
            code.add(new FieldInsnNode(GETFIELD, owner.name, field.name, field.desc));
            return true;
        }
        return false;
    }

    private static boolean clock(ClassNode owner) {
        for (MethodNode method : owner.methods) {
            if (!method.desc.equals("()V") || (method.access & ACC_STATIC) != 0 ||
                    !(method.name.equals("func_71411_J") || method.name.equals("runGameLoop"))) continue;
            InsnList code = new InsnList();
            if (!load(owner, code, "field_71441_e", "world", "L")
                || !load(owner, code, "field_71462_r", "currentScreen", "L")
                || !load(owner, code, "field_71415_G", "inGameHasFocus", "Z")
                || !load(owner, code, "field_71474_y", "gameSettings", "L")) return false;
            code.add(new MethodInsnNode(INVOKESTATIC, CORE, "frame",
                    "(Ljava/lang/Object;Ljava/lang/Object;ZLjava/lang/Object;)V", false));
            method.instructions.insert(code);
            return true;
        }
        return false;
    }

    static boolean install(ClassNode owner, String target) {
        if (CLIENT.equals(target)) return clock(owner);
        boolean changed = false;
        for (MethodNode method : owner.methods) {
            for (AbstractInsnNode insn : method.instructions.toArray()) {
                String hook = null;
                if (insn.getOpcode() == GETFIELD) {
                    FieldInsnNode f = (FieldInsnNode)insn;
                    if (!SETTINGS.equals(f.owner)) continue;
                    if ("I".equals(f.desc)) {
                        if (f.name.equals("field_74362_aa") || f.name.equals("particleSetting")) hook = "particles";
                        if (f.name.equals("field_151451_c") || f.name.equals("renderDistanceChunks")) hook = "distance";
                    } else if ("Z".equals(f.desc) && (f.name.equals("field_181151_V") || f.name.equals("entityShadows"))) {
                        hook = "shadows";
                    }
                } else if (insn.getOpcode() == INVOKEVIRTUAL) {
                    MethodInsnNode call = (MethodInsnNode)insn;
                    if (SETTINGS.equals(call.owner) && call.desc.equals("()I") &&
                        (call.name.equals("func_181147_e") || call.name.equals("shouldRenderClouds"))) hook = "clouds";
                }
                if (hook == null) continue;
                method.instructions.insert(insn, new MethodInsnNode(INVOKESTATIC, CORE, hook,
                        hook.equals("shadows") ? "(Z)Z" : "(I)I", false));
                changed = true;
            }
        }
        return changed;
    }
}
