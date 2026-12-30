import java.nio.file.*;

class Main {
    public static void main(String[] args) {
        Files.writeString(Path.of("/no/such/dir/a.txt"), "data");
        System.out.println("saved");
    }
}
