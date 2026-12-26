import java.util.Arrays;

public final class CheckSession {
    public static void main(String[] args) {
        String[] expected = {"--version", "test", "--accessToken", "sample-token"};
        if (!Arrays.equals(args, expected) || System.getProperty("sun.java.command").contains("sample-token")) {
            throw new AssertionError("Incorrect session handoff");
        }
    }
}
