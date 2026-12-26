package checks;

import java.lang.reflect.*;
import java.util.Random;
import lab.Transformer;
import org.objectweb.asm.*;
import org.objectweb.asm.tree.*;

public class RenderCheck extends ClassLoader {
    public static class FakeGL {
        public static int generated, bound, deleted, R;
        public static int func_176073_e() {return ++generated;}
        public static void g(int target,int id) {bound=id;}
        public static void g(int id) {deleted++;}
    }
    Class<?> patch(String name,String target)throws Exception {
        ClassNode type=new ClassNode();
        new ClassReader(name).accept(type,0);
        for(MethodNode m:type.methods){
            if(m.desc.equals("(DDDDDD)Z")) m.name="func_78553_b";
            if(m.name.equals("a") && m.desc.equals("()V")) {
                m.name="func_177359_a";
            }
            for(AbstractInsnNode insn:m.instructions.toArray()){
                if(insn instanceof MethodInsnNode){
                    MethodInsnNode call=(MethodInsnNode)insn;
                    if(call.owner.equals("cii")){
                        call.owner=org.objectweb.asm.Type.getInternalName(FakeGL.class);
                        if(call.name.equals("e"))call.name="func_176073_e";
                    }
                    if(call.owner.equals("cdz") && call.name.equals("a") && call.desc.equals("()V"))
                        call.name="func_177359_a";
                }
                if(insn instanceof FieldInsnNode){
                    FieldInsnNode field=(FieldInsnNode)insn;
                    if(field.owner.equals("cii"))field.owner=org.objectweb.asm.Type.getInternalName(FakeGL.class);
                }
            }
        }
        ClassWriter out=new ClassWriter(0);
        type.accept(out);
        byte[] bytes=out.toByteArray();
        byte[] patched=new Transformer().transform(name,"net.minecraft.client.renderer."+target,bytes);
        if(patched==bytes) throw new AssertionError(target);
        return defineClass(name,patched,0,patched.length);
    }
    public static void main(String[] args)throws Exception {
        System.setProperty("chunklab.frustum","true");
        System.setProperty("chunklab.lazy","true");
        RenderCheck loader=new RenderCheck();
        Class<?> base=Class.forName("byb"), fast=loader.patch("byb","culling.ClippingHelper");
        Object original=base.newInstance(), optimized=fast.newInstance();
        Class<?>[] params={double.class,double.class,double.class,double.class,double.class,double.class};
        Method reference=base.getMethod("b",params), check=fast.getMethod("func_78553_b",params);
        Random random=new Random(37);
        float[][] planes=(float[][])base.getField("a").get(original);
        fast.getField("a").set(optimized,planes);
        for(int test=0;test<100000;test++){
            for(float[] plane:planes)for(int i=0;i<4;i++)plane[i]=random.nextInt(25)-12;
            Object[] bounds=new Object[6];
            for(int i=0;i<3;i++){
                double low=random.nextInt(40)-20;
                bounds[i]=low;
                bounds[i+3]=low+random.nextInt(24);
            }
            if(!reference.invoke(original,bounds).equals(check.invoke(optimized,bounds)))throw new AssertionError(test);
        }
        Class<?> vbo=loader.patch("cdz","vertex.VertexBuffer");
        Constructor<?> create=vbo.getConstructors()[0];
        Method bind=vbo.getMethod("func_177359_a"), delete=vbo.getMethod("c");
        Object unused=create.newInstance(new Object[]{null});
        delete.invoke(unused);
        Object used=create.newInstance(new Object[]{null});
        if(FakeGL.generated!=0 || FakeGL.deleted!=0)throw new AssertionError();
        bind.invoke(used);
        bind.invoke(used);
        if(FakeGL.generated!=1 || FakeGL.bound!=1)throw new AssertionError();
        delete.invoke(used);
        if(FakeGL.deleted!=1)throw new AssertionError();
        System.out.println("100000 boxes and lazy buffer lifecycle OK");
    }
}
