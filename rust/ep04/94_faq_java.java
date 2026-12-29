class Main {
    static byte fibo(byte n) {
        if (n < 2) return n;
        return (byte) (fibo((byte) (n - 1)) + fibo((byte) (n - 2)));
    }

    public static void main(String[] args) {
        System.out.println(fibo((byte) 13));
        System.out.println(Integer.MAX_VALUE + 1);
    }
}
