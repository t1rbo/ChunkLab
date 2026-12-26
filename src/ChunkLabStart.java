import java.io.DataInputStream;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

// Keep the session out of the OS command line, including for vanilla launches.
public final class ChunkLabStart {
    public static void main(String[] args) throws Exception {
        String target = args[0];
        String[] game = Arrays.copyOfRange(args, 1, args.length + 2);
        game[game.length - 2] = "--accessToken";
        try (DataInputStream input = new DataInputStream(System.in)) {
            int length = input.readInt();
            if (length < 1 || length > 65536) throw new IllegalArgumentException("Invalid session length");
            byte[] bytes = new byte[length];
            try {
                input.readFully(bytes);
                game[game.length - 1] = new String(bytes, StandardCharsets.UTF_8);
            } finally {
                Arrays.fill(bytes, (byte) 0);
            }
        }
        Class.forName(target).getMethod("main", String[].class).invoke(null, (Object) game);
    }
}
