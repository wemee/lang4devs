class Main {
    public static void main(String[] args) {
        String a = "foo";
        String b = "foo";
        String c = new String("foo");
        System.out.println(a == b);
        System.out.println(a == c);
        System.out.println(a.equals(c));
    }
}
