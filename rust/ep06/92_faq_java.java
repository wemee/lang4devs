import java.util.*;

class Main {
    static void remove2(Integer... items) {
        List<Integer> a = new ArrayList<>(List.of(items));
        try {
            for (Integer x : a) {
                if (x == 2) a.remove(x);
            }
            System.out.println(a);
        } catch (ConcurrentModificationException e) {
            System.out.println("ConcurrentModificationException");
        }
    }

    public static void main(String[] args) {
        remove2(1, 2, 2, 3);
        remove2(1, 2, 3);
    }
}
