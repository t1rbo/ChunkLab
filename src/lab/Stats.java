package lab;

import java.io.*;
import java.nio.*;
import java.nio.file.*;
import java.util.*;

public final class Stats {
    private static final ThreadLocal<Sample> local = ThreadLocal.withInitial(Sample::new);
    private static final List<Long> rebuilds = new ArrayList<>();
    private static final List<Long> uploads = new ArrayList<>();
    private static long copyTime, calls, words, nativeCalls;
    private static volatile boolean rust;
    private static Path reports;
    private static final java.util.concurrent.ExecutorService writer =
            java.util.concurrent.Executors.newSingleThreadExecutor(task -> {
                Thread thread = new Thread(task, "ChunkLab reports");
                thread.setDaemon(true);
                return thread;
            });
    private static final java.util.concurrent.atomic.AtomicLong graphs = new java.util.concurrent.atomic.AtomicLong();
    private static volatile java.lang.reflect.Field visibilityBits;
    private static native long visibility(long[] blocks);

    public static synchronized void start(File game) {
        if (rust) return;
        boolean enabled = !new File(game, "config/chunklab-java.flag").exists();
        if (Boolean.parseBoolean(System.getProperty("chunklab.rust", Boolean.toString(enabled)))) {
            rust = load();
        }
        System.out.println("[ChunkLab] startup engine=" + (rust ? "Rust" : "Java"));
        reports = new File(game, "logs/chunklab").toPath();
        publish("startup", new Properties());
    }

    private static void publish(String name, Properties data) {
        if (reports == null) return;
        data.setProperty("engine", rust ? "Rust" : "Java");
        data.setProperty("time", Long.toString(System.currentTimeMillis()));
        Path directory = reports;
        writer.execute(() -> {
            try {
                Files.createDirectories(directory);
                Path temp = Files.createTempFile(directory, "report", ".tmp");
                try {
                    try (OutputStream out = Files.newOutputStream(temp)) {
                        data.store(out, "ChunkLab");
                    }
                    Files.move(temp, directory.resolve(name + ".properties"),
                            StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING);
                } finally {
                    Files.deleteIfExists(temp);
                }
            } catch (IOException | SecurityException ex) {
                System.err.println("[ChunkLab] Report unavailable: " + ex);
            }
        });
    }

    public static Object compute(BitSet blocks, Class<?> resultType) {
        if (!rust || blocks.length() > 4096) return null;
        int count = blocks.cardinality();
        if (count < 256 || count == 4096) return null;
        try {
            java.lang.reflect.Field field = visibilityBits;
            if (field == null) {
                for (java.lang.reflect.Field candidate : resultType.getDeclaredFields()) {
                    if (candidate.getType() == BitSet.class &&
                            !java.lang.reflect.Modifier.isStatic(candidate.getModifiers())) {
                        if (field != null) return null;
                        field = candidate;
                    }
                }
                if (field == null) return null;
                field.setAccessible(true);
                visibilityBits = field;
            }
            Object result = resultType.getConstructor().newInstance();
            BitSet bits = (BitSet) field.get(result);
            bits.or(BitSet.valueOf(new long[]{visibility(blocks.toLongArray())}));
            graphs.incrementAndGet();
            return result;
        } catch (ReflectiveOperationException | LinkageError | RuntimeException ex) {
            rust = false;
            System.err.println("[ChunkLab] Visibility fallback: " + ex);
            return null;
        }
    }
    private static long started = System.nanoTime();

    private static boolean load() {
        try (InputStream input = Stats.class.getResourceAsStream("/chunklab.dll")) {
            Path path = Files.createTempFile("chunklab-", ".dll");
            path.toFile().deleteOnExit();
            Files.copy(input, path, StandardCopyOption.REPLACE_EXISTING);
            System.load(path.toAbsolutePath().toString());
            if (visibility(new long[]{1}) != (1L << 36) - 1)
                throw new IllegalStateException("Native self-test failed");
            System.out.println("[ChunkLab] Rust enabled");
            return true;
        } catch (IOException | LinkageError | RuntimeException ex) {
            System.err.println("[ChunkLab] Java fallback: " + ex);
            return false;
        }
    }

    private static final class Sample {
        long rebuild, upload, nanos, count, size, nativeCount;
    }

    public static void beginRebuild() {
        Sample s = local.get();
        s.nanos = s.count = s.size = s.nativeCount = 0;
        s.rebuild = System.nanoTime();
    }

    public static void abortRebuild() { local.get().rebuild = 0; }
    public static void abortUpload() { local.get().upload = 0; }
    public static void beginUpload() { local.get().upload = System.nanoTime(); }

    public static void endRebuild() {
        Sample s = local.get();
        long elapsed = System.nanoTime() - s.rebuild;
        s.rebuild = 0;
        synchronized (Stats.class) {
            rebuilds.add(elapsed);
            calls += s.count;
            words += s.size;
            copyTime += s.nanos;
            nativeCalls += s.nativeCount;
            report();
        }
    }

    public static void endUpload() {
        Sample s = local.get();
        long elapsed = System.nanoTime() - s.upload;
        s.upload = 0;
        synchronized (Stats.class) {
            uploads.add(elapsed);
            report();
        }
    }

    private static native boolean copy(IntBuffer destination, int offset, int[] data, int length);

    public static IntBuffer put(IntBuffer dest, int[] data) {
        Sample s = local.get();
        if (s.rebuild == 0) return dest.put(data);
        long start = System.nanoTime();
        boolean copied = false;
        if (rust && dest.isDirect() && !dest.isReadOnly() && dest.order() == ByteOrder.nativeOrder()
                && data.length <= dest.remaining()) {
            try {
                copied = copy(dest, dest.position(), data, data.length);
            } catch (LinkageError ex) {
                rust = false;
                System.err.println("[ChunkLab] Java fallback: " + ex);
            }
        }
        if (copied) {
            dest.position(dest.position() + data.length);
            s.nativeCount++;
        } else {
            dest.put(data);
        }
        s.nanos += System.nanoTime() - start;
        s.count++;
        s.size += data.length;
        return dest;
    }

    private static String summary(List<Long> values) {
        if (values.isEmpty()) return "n=0";
        Collections.sort(values);
        int n = values.size();
        long sum = 0;
        for (long value : values) sum += value;
        return String.format(Locale.ROOT, "n=%d mean=%.3f p50=%.3f p95=%.3f max=%.3f ms",
                n, sum / (n * 1e6), values.get((n-1)/2) / 1e6,
                values.get((int)Math.ceil(n * .95)-1) / 1e6, values.get(n-1) / 1e6);
    }

    private static void report() {
        long now = System.nanoTime();
        if (now - started < 5_000_000_000L) return;
        long graphCount = graphs.getAndSet(0);
        String rebuildStats = summary(rebuilds);
        if (!rebuilds.isEmpty()) {
            Properties data = new Properties();
            int count = rebuilds.size();
            data.setProperty("sections", Integer.toString(count));
            data.setProperty("p95", String.format(Locale.ROOT, "%.3f",
                    rebuilds.get((int)Math.ceil(count * .95) - 1) / 1e6));
            data.setProperty("graphs", Long.toString(graphCount));
            data.setProperty("copies", Long.toString(nativeCalls));
            publish(rust ? "rust" : "java", data);
        }
        System.out.printf(Locale.ROOT,
            "[ChunkLab] graphs=%d rebuild{%s} upload{%s} copy calls=%d rust=%d bytes=%d total=%.3f ms mean=%.3f us%n",
            graphCount,
            rebuildStats, summary(uploads), calls, nativeCalls, words * 4,
            copyTime / 1e6, calls == 0 ? 0 : copyTime / (calls * 1e3));
        rebuilds.clear();
        uploads.clear();
        calls = nativeCalls = words = copyTime = 0;
        started = now;
    }
}
