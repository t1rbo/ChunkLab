package lab;

import org.objectweb.asm.*;
import org.objectweb.asm.tree.*;
import java.util.*;
import java.util.jar.JarFile;

// With no argument, run deterministic CI checks. Optionally inspect a local 1.12.2 client.
public final class AdaptiveCheck {
    static void check(boolean ok) { if (!ok) throw new AssertionError(); }

    static void simulate(int target) {
        Adaptive.Controller c = new Adaptive.Controller();
        long now = 1;
        c.sample(now);
        for (int i=1; i<=target*2; i++) {
            c.sample(1 + i*1_000_000_000L/target);
        }
        check(c.fps == target);
        now += 2_000_000_000L;
        check(c.adjust(now,target,false)==0);
        c.fps = target/2;
        check(c.adjust(now+=2_000_000_000L,target,false)==0);
        c.sample(now+1_000_000_000L);
        check(c.low == 0 && c.frames == 0);
        for (int i=0;i<35;i++) c.adjust(now+=2_000_000_000L,target,false);
        check(c.step==4);
        c.fps = target;
        for (int i=0;i<15;i++) c.adjust(now+=2_000_000_000L,target,false);
        check(c.step==4);
        c.fps = target*2;
        for (int i=0;i<50;i++) c.adjust(now+=2_000_000_000L,target,false);
        check(c.step==0);
        c.step=1;
        c.pause();
        c.fps=target;
        for(int i=0;i<10;i++) c.adjust(now+=2_000_000_000L,target,true);
        check(c.step==0);
    }

    static void inspect(JarFile jar, String raw, String target, String... expected)throws Exception {
        ClassNode node=new ClassNode();
        new ClassReader(jar.getInputStream(jar.getJarEntry(raw+".class"))).accept(node,0);
        // Map only the names used by these hooks, using 1.12.2 joined.srg.
        Map<String,String> names=new HashMap<>();
        names.put("f","field_71441_e"); names.put("m","field_71462_r");
        names.put("x","field_71415_G"); names.put("t","field_71474_y");
        if(raw.equals("bib")) for(FieldNode f:node.fields) f.name=names.getOrDefault(f.name,f.name);
        for(MethodNode m:node.methods){
            if(raw.equals("bib") && m.name.equals("az") && m.desc.equals("()V")) m.name="func_71411_J";
            for(AbstractInsnNode insn:m.instructions.toArray()){
                if(insn instanceof FieldInsnNode){
                    FieldInsnNode f=(FieldInsnNode)insn;
                    if(!f.owner.equals("bid"))continue;
                    f.owner="net/minecraft/client/settings/GameSettings";
                    if(f.name.equals("aH"))f.name="field_74362_aa";
                    if(f.name.equals("e"))f.name="field_151451_c";
                    if(f.name.equals("M"))f.name="field_181151_V";
                } else if(insn instanceof MethodInsnNode){
                    MethodInsnNode call=(MethodInsnNode)insn;
                    if(call.owner.equals("bid") && call.name.equals("e") && call.desc.equals("()I")){
                        call.owner="net/minecraft/client/settings/GameSettings";
                        call.name="func_181147_e";
                    }
                }
            }
        }
        ClassWriter writer=new ClassWriter(0);
        node.accept(writer);
        byte[] before=writer.toByteArray();
        byte[] after=new Transformer().transform(raw,"net.minecraft.client."+target,before);
        check(after!=before);
        ClassNode result=new ClassNode();
        new ClassReader(after).accept(result,0);
        Set<String> found=new HashSet<>();
        for(MethodNode m:result.methods) for(AbstractInsnNode insn:m.instructions.toArray()){
            if(insn instanceof MethodInsnNode && ((MethodInsnNode)insn).owner.equals("lab/Adaptive"))
                found.add(((MethodInsnNode)insn).name);
        }
        check(found.equals(new HashSet<>(Arrays.asList(expected))));
    }

    public static void main(String[] args)throws Exception{
        System.setProperty("chunklab.fps","120");
        check(Adaptive.valid(59)==0 && Adaptive.valid(0)==0);
        for(int target:new int[]{60,120,144}) simulate(target);
        java.lang.reflect.Field level=Adaptive.class.getDeclaredField("level");
        level.setAccessible(true);
        level.setInt(null,4);
        check(Adaptive.particles(0)==2 && Adaptive.clouds(2)==0 && !Adaptive.shadows(true));
        check(Adaptive.distance(12)==8 && Adaptive.distance(5)==4 && Adaptive.distance(2)==2);
        level.setInt(null,0);
        check(Adaptive.distance(12)==12 && Adaptive.shadows(true) && Adaptive.clouds(2)==2);
        if(args.length>0) try(JarFile jar=new JarFile(args[0])){
            inspect(jar,"bib","Minecraft","frame");
            inspect(jar,"buy","renderer.RenderGlobal","particles","distance","clouds");
            inspect(jar,"buq","renderer.EntityRenderer","particles","distance","clouds");
            inspect(jar,"bzg","renderer.entity.Render","shadows");
        }
        System.out.println("Adaptive FPS checks passed");
    }
}
