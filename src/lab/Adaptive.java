package lab;

import java.util.Properties;
import java.lang.reflect.Field;

/** Temporary render overrides. GameSettings remains the player's source of truth. */
public final class Adaptive {
    static final int TARGET = valid(Integer.getInteger("chunklab.fps", 0));
    private static final Controller control = new Controller();
    private static volatile int level;
    private static int worldId;
    private static boolean failed;

    static int valid(int fps) {
        return fps == 60 || fps == 120 || fps == 144 ? fps : 0;
    }

    static final class Controller {
        long last, elapsed, waitUntil;
        int frames, low, high, step, fps;

        void pause() {
            last = elapsed = 0;
            frames = low = high = 0;
        }

        // Measure complete frames, including display sync, over two-second windows.
        boolean sample(long now) {
            long dt = now - last;
            if (last == 0 || dt <= 0 || dt > 500_000_000L) {
                pause();
                last = now;
                return false;
            }
            last = now;
            elapsed += dt;
            frames++;
            if (elapsed < 2_000_000_000L) return false;
            fps = (int)Math.round(frames * 1e9 / elapsed);
            frames = 0;
            elapsed = 0;
            return true;
        }

        int adjust(long now, int target, boolean limited) {
            if (now < waitUntil) return step;
            low = fps < target * .90 ? low + 1 : 0;
            high = fps >= target * (limited ? .99 : 1.08) ? high + 1 : 0;
            int before = step;
            if (low >= 2 && step < 4) step++;
            else if (high >= (limited ? 10 : 4) && step > 0) step--;
            if (before != step) {
                low = high = 0;
                // A distance change rebuilds the render grid. Ignore its transient cost.
                waitUntil = now + (Math.max(before, step) >= 3 ? 20L : 4L) * 1_000_000_000L;
            }
            return step;
        }
    }

    private static Field field(Class<?> type, String srg, String mcp) throws NoSuchFieldException {
        try { return type.getField(srg); }
        catch (NoSuchFieldException e) { return type.getField(mcp); }
    }

    private static int refreshRate() {
        try {
            Object mode = Class.forName("org.lwjgl.opengl.Display").getMethod("getDisplayMode").invoke(null);
            return (Integer)mode.getClass().getMethod("getFrequency").invoke(mode);
        } catch (ReflectiveOperationException | LinkageError ex) {
            return 0;
        }
    }

    public static void frame(Object world, Object screen, boolean focused, Object settings) {
        if (failed || TARGET == 0) return;
        try {
            int id = System.identityHashCode(world);
            if (worldId != id) {
                control.pause();
                worldId = id;
                level = control.step = 0;
                control.waitUntil = System.nanoTime() + 6_000_000_000L;
            }
            if (world == null || screen != null || !focused || settings == null) {
                control.pause();
                return;
            }
            long now = System.nanoTime();
            if (!control.sample(now)) return;
            Class<?> type = settings.getClass();
            int cap = field(type, "field_74350_i", "limitFramerate").getInt(settings);
            boolean sync = field(type, "field_74352_v", "enableVsync").getBoolean(settings);
            int hz = sync ? refreshRate() : 0;
            if (cap <= 0 || cap >= 260) cap = Integer.MAX_VALUE;
            if (hz > 0) cap = Math.min(cap, hz);
            int target = Math.min(TARGET, cap);
            level = control.adjust(now, target, cap <= TARGET * 1.08);
            Properties data = new Properties();
            data.setProperty("fps", Integer.toString(control.fps));
            data.setProperty("target", Integer.toString(TARGET));
            data.setProperty("effective", Integer.toString(target));
            data.setProperty("level", Integer.toString(level));
            Stats.publish("adaptive", data);
        } catch (ReflectiveOperationException | RuntimeException | LinkageError e) {
            failed = true;
            level = 0;
            System.err.println("[ChunkLab] Adaptive FPS disabled: " + e);
        }
    }

    public static int particles(int original) { return Math.max(original, Math.min(2, level)); }
    public static int clouds(int original) { return Math.min(original, Math.max(0, 2 - level)); }
    public static boolean shadows(boolean original) { return original && level < 2; }
    public static int distance(int original) {
        int reduction = 2 * Math.max(0, level - 2);
        return Math.min(original, Math.max(4, original - reduction));
    }
}
