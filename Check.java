package checks;
import java.util.*;
import java.lang.reflect.*;
import lab.*;
import org.objectweb.asm.*;
import org.objectweb.asm.tree.*;

public class Check extends ClassLoader {
    static BitSet evaluate(Class<?> type, String name, BitSet data) throws Exception {
        Object graph = type.getConstructor().newInstance();
        Field bits = type.getDeclaredField("d");
        bits.setAccessible(true);
        ((BitSet) bits.get(graph)).or(data);
        Field free = type.getDeclaredField("f");
        free.setAccessible(true);
        free.setInt(graph, 4096 - data.cardinality());
        Object result = type.getMethod(name).invoke(graph);
        Field output = result.getClass().getDeclaredField("b");
        output.setAccessible(true);
        return ((BitSet) output.get(result)).get(0, 36);
    }

    public static void main(String[] args) throws Exception {
        new Plugin().injectData(Collections.singletonMap("mcLocation", new java.io.File("build")));
        ClassNode node = new ClassNode();
        new ClassReader("bxu").accept(node, 0);
        for (MethodNode method : node.methods)
            if (method.desc.equals("()Lbxv;")) method.name = "computeVisibility";
        ClassWriter writer = new ClassWriter(0);
        node.accept(writer);
        byte[] code = new Transformer().transform("bxu", "net.minecraft.client.renderer.chunk.VisGraph", writer.toByteArray());
        Check loader = new Check();
        Class<?> patched = loader.defineClass("bxu", code, 0, code.length);
        ClassWriter helper = new ClassWriter(0);
        new ClassReader("bxu$1").accept(helper, 0);
        byte[] inner = helper.toByteArray();
        loader.defineClass("bxu$1", inner, 0, inner.length);
        Random random = new Random(48);
        for (int test = 0; test < 250; test++) {
            BitSet blocks = new BitSet();
            for (int i = 0; i < 4096; i++) {
                if (test < 3 ? (i >> (test * 4) & 15) == 7 : random.nextInt(100) < 10 + test % 90)
                    blocks.set(i);
            }
            if (!evaluate(Class.forName("bxu"), "a", blocks).equals(evaluate(patched, "computeVisibility", blocks)))
                throw new AssertionError(test);
        }
        Field counter = Stats.class.getDeclaredField("graphs");
        counter.setAccessible(true);
        System.out.println("250 matched. Rust graphs=" + counter.get(null));
        if (!counter.get(null).toString().equals(args[0])) throw new AssertionError();
    }
}
