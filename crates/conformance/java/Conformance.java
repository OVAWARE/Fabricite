package conf;

import java.util.*;
import java.util.function.*;
import java.util.regex.*;
import java.nio.file.*;
import java.io.*;
import java.lang.reflect.*;
import com.google.gson.*;
import com.google.gson.annotations.SerializedName;
import com.google.gson.reflect.TypeToken;

public class Conformance implements net.fabricmc.api.ModInitializer {
    interface Shape { double area(); default String label() { return getClass().getSimpleName() + "(" + area() + ")"; } }
    record Circle(double r) implements Shape { public double area() { return Math.floor(r * r * 314) / 100; } }
    record Rect(int w, int h) implements Shape { public double area() { return w * h; } }
    enum Color { RED, GREEN, BLUE; Color next() { return values()[(ordinal() + 1) % values().length]; } }
    static abstract class Animal { protected String name; Animal(String n) { name = n; } abstract String sound(); public String toString() { return name + " says " + sound(); } }
    static class Dog extends Animal { Dog() { super("dog"); } String sound() { return "woof"; } }
    static class Puppy extends Dog { String sound() { return "yip (" + super.sound() + ")"; } }
    static class Boom extends RuntimeException { final int code; Boom(String m, int code) { super(m); this.code = code; } }

    static int counter;
    static final long BIG = 9_000_000_000L;

    public void onInitialize() { run(); GameConformance.run(); ConfigConformance.run(); }

    static void out(Object line) { System.out.println(line); }

    public static void run() {
        // integer and long arithmetic, overflow, division, shifts
        int a = Integer.MAX_VALUE; a += 1; out("overflow " + a);
        out("div " + (-7 / 2) + " rem " + (-7 % 2) + " min/-1 " + (Integer.MIN_VALUE / -1));
        out("shifts " + (1 << 33) + " " + (-16 >> 2) + " " + (-16 >>> 28) + " " + (1L << 40) + " " + (-1L >>> 60));
        long l = BIG * 3; out("long " + l + " " + (l % 7) + " " + Long.MAX_VALUE + " " + (Long.MIN_VALUE - 1));
        out("bits " + (0xF0 & 0x3C) + " " + (0xF0 | 0x0F) + " " + (0xFF ^ 0x0F) + " " + (~5));
        // floating point and conversions
        double d = 0.1 + 0.2; out("double " + d + " " + (float) d + " " + (1.0 / 0) + " " + (0.0 / 0) + " " + (-1.0 / 0));
        out("casts " + (int) 3.99 + " " + (int) -3.99 + " " + (int) Double.NaN + " " + (int) 1e20 + " " + (long) -1e30 + " " + (byte) 200 + " " + (short) 70000 + " " + (char) 65);
        out("float " + 1.5f + " " + 100.0f / 3 + " " + 1e10f + " " + 1.0E-5 + " " + 123456789.0 + " " + 1e7);
        out("compare " + (Double.NaN > 1) + " " + (Double.NaN < 1) + " " + (0.0 == -0.0) + " " + Double.compare(0.0, -0.0));
        char c = 'a'; c += 2; out("char " + c + " " + (int) c + " " + (char) (c + 1) + " " + Character.isDigit('7'));
        // control flow
        StringBuilder sb = new StringBuilder();
        for (int i = 0; i < 20; i++) { if (i % 3 == 0) continue; if (i > 15) break; sb.append(i).append(','); }
        out("loop " + sb);
        int w = 0; do { w += 7; } while (w < 50); out("do " + w);
        out("ternary " + (w > 50 ? "big" : "small") + " " + (w > 100 ? 1 : w > 40 ? 2 : 3));
        // switches: tableswitch, lookupswitch, strings, enums, patterns
        for (int k : new int[] {1, 2, 5, 100, -3}) out("switch " + k + " " + table(k) + " " + lookup(k));
        for (String s : new String[] {"apple", "pear", "fig", "Aa", "BB"}) out("string switch " + s + " " + strings(s));
        for (Color col : Color.values()) out("enum " + col + " " + col.ordinal() + " " + col.next() + " " + colorName(col));
        out("enum valueOf-free " + Color.BLUE.name() + " " + Color.RED.compareTo(Color.BLUE));
        Object[] things = {new Circle(2), new Rect(3, 4), "text", 42, null};
        for (Object o : things) out("pattern " + describe(o));
        // records
        Circle c1 = new Circle(1.5), c2 = new Circle(1.5);
        out("record " + c1 + " eq " + c1.equals(c2) + " hash " + (c1.hashCode() == c2.hashCode()) + " " + new Rect(2, 5));
        // inheritance and interfaces
        List<Animal> animals = List.of(new Dog(), new Puppy());
        for (Animal an : animals) out("virtual " + an);
        Shape sh = new Rect(2, 3); out("default method " + sh.label());
        // exceptions
        out("catch " + safeDivide(10, 0) + " " + safeDivide(10, 3));
        try { throw new Boom("custom", 7); } catch (Boom b) { out("boom " + b.getMessage() + " " + b.code); }
        out("finally " + withFinally(true) + " " + withFinally(false) + " counter " + counter);
        try { Object o = "s"; Integer bad = (Integer) o; out("no"); } catch (ClassCastException e) { out("cce caught"); }
        try { int[] arr = new int[2]; arr[5] = 1; } catch (ArrayIndexOutOfBoundsException e) { out("aioobe " + e.getMessage()); }
        try { String s = null; s.length(); } catch (NullPointerException e) { out("npe caught"); }
        try { Integer.parseInt("x1"); } catch (NumberFormatException e) { out("nfe " + e.getMessage()); }
        try { nested(3); } catch (IllegalStateException e) { out("nested " + e.getMessage()); }
        // arrays
        int[][] grid = new int[3][4]; grid[1][2] = 5; out("grid " + grid.length + "x" + grid[0].length + " " + grid[1][2] + " " + Arrays.toString(grid[1]));
        long[] longs = {3, 1, 2}; double[] ds = new double[2]; ds[1] = 2.5; out("arrays " + longs[0] + " " + ds[1] + " " + new boolean[2][3][1].length + " " + new char[] {'h', 'i'}.length);
        String[] words = "the quick brown fox".split(" "); out("split " + words.length + " " + String.join("-", words));
        // lambdas, method references, functional interfaces
        Function<Integer, Integer> square = x -> x * x;
        BiFunction<Integer, Integer, Integer> add = Integer::sum;
        Supplier<List<String>> make = ArrayList::new;
        int base = 10; IntUnaryOperator plusBase = x -> x + base;
        out("lambda " + square.apply(7) + " " + add.apply(3, 4) + " " + make.get().size() + " " + plusBase.applyAsInt(5) + " " + Conformance.<Integer, Integer, Integer>compose(square, x -> x + 1).apply(3));
        Runnable r = () -> counter += 100; r.run(); out("runnable " + counter);
        Comparator<String> byLength = Comparator.comparingInt(String::length);
        // collections
        Map<String, Integer> counts = new HashMap<>();
        for (String word : "a b a c b a".split(" ")) counts.merge(word, 1, Integer::sum);
        out("map " + counts.get("a") + " " + counts.get("b") + " " + counts.getOrDefault("z", -1) + " " + counts.size() + " " + counts.containsKey("c"));
        List<Integer> nums = new ArrayList<>(List.of(5, 3, 9, 1)); Collections.sort(nums); out("sorted " + nums);
        nums.removeIf(n -> n > 4); out("removeIf " + nums + " " + nums.contains(3) + " " + nums.indexOf(3));
        Set<String> set = new HashSet<>(); set.add("x"); set.add("x"); set.add("y"); out("set " + set.size());
        Iterator<Integer> it = nums.iterator(); int sum = 0; while (it.hasNext()) sum += it.next(); out("iterator " + sum);
        Optional<String> opt = Optional.of("v"); out("optional " + opt.map(v -> v + "!").orElse("none") + " " + Optional.empty().isPresent());
        // strings
        String s = "  Hello, World  ";
        out("string [" + s.trim() + "] " + s.length() + " " + s.trim().toUpperCase() + " " + s.indexOf("World") + " " + s.trim().substring(7) + " " + s.trim().charAt(4) + " " + "abc".compareTo("abd") + " " + "hi".repeat(3));
        out("format " + String.format("%d-%s-%.2f", 5, "x", 3.14159) + " " + "a,b,,c".split(",").length + " " + "Hello".hashCode() + " " + "".isEmpty());
        out("builder " + new StringBuilder("abc").reverse() + " " + new StringBuilder().append(1).append('c').append(2.5).append(true).append((Object) null));
        out("boxing " + Integer.valueOf(127).equals(127) + " " + Long.valueOf(5).hashCode() + " " + Boolean.parseBoolean("TRUE") + " " + Integer.toHexString(255) + " " + Integer.MAX_VALUE);
        // static state and recursion
        out("fib " + fib(20) + " " + factorial(20));
        out("math " + Math.max(3, 9) + " " + Math.abs(-4.5) + " " + Math.sqrt(144) + " " + Math.pow(2, 10) + " " + Math.round(2.5) + " " + Math.round(-2.5) + " " + Math.floorMod(-7, 3));
        more();
        reflection();
        gson();
        out("done");
    }

    static void more() {
        // regular expressions
        out("regex split " + Arrays.toString("a1b22c333d".split("\\d+")) + " " + Arrays.toString("x, y ,z".split("\\s*,\\s*")) + " " + Arrays.toString("a:b:c".split(":", 2)) + " " + Arrays.toString("boo:and:foo".split("o", -1)) + " " + Arrays.toString("abc".split("")));
        out("regex replace " + "hello world".replaceAll("(\\w+) (\\w+)", "$2 $1") + " " + "aaa".replaceFirst("a", "b") + " " + "a.b.c".replaceAll("\\.", "\\$") + " " + "Tab\tHere".replaceAll("\\s", "_") + " " + "x".replaceAll("", "-"));
        out("regex matches " + "abc123".matches("[a-z]+\\d+") + " " + "abc".matches("ab") + " " + "ABC".matches("(?i)abc") + " " + "a+b".matches(Pattern.quote("a+b")) + " " + "Hello".matches("\\p{Upper}\\p{Lower}+"));
        Matcher m = Pattern.compile("(?<key>\\w+)=(?<val>\\d+)").matcher("a=1, bb=22, ccc=333");
        StringBuilder found = new StringBuilder();
        while (m.find()) found.append(m.group("key")).append(':').append(m.group(2)).append('@').append(m.start()).append('-').append(m.end(1)).append(' ');
        out("matcher " + found + m.groupCount());
        Matcher color = Pattern.compile("&([0-9a-f])").matcher("&aHi &bthere");
        StringBuffer sb = new StringBuffer();
        while (color.find()) color.appendReplacement(sb, "<" + color.group(1) + ">");
        color.appendTail(sb);
        out("append " + sb + " " + Pattern.compile("o").matcher("foo").replaceAll(r -> r.group().toUpperCase()) + " " + Pattern.compile("\\d").asPredicate().test("a1") + " " + Pattern.compile("\\d").asMatchPredicate().test("a1"));
        out("pattern flags " + Pattern.compile("^b", Pattern.MULTILINE).matcher("a\nb").find() + " " + Pattern.compile("A.B", Pattern.CASE_INSENSITIVE | Pattern.DOTALL).matcher("a\nb").matches() + " " + Pattern.matches("[^abc]+", "xyz"));
        try { Pattern.compile("(unclosed"); out("no error"); } catch (PatternSyntaxException e) { out("syntax error caught"); }
        // composed functions
        Predicate<String> longWord = w -> w.length() > 3;
        Predicate<String> startsA = w -> w.startsWith("a");
        out("predicates " + longWord.and(startsA).test("apple") + " " + longWord.and(startsA).test("axe") + " " + longWord.or(startsA).test("axe") + " " + longWord.negate().test("axe") + " " + Predicate.not(longWord).test("pear") + " " + Predicate.isEqual("x").test("x"));
        Function<Integer, Integer> doubled = x -> x * 2;
        Function<Integer, Integer> inc = x -> x + 1;
        out("functions " + doubled.andThen(inc).apply(5) + " " + doubled.compose(inc).apply(5) + " " + Function.<String>identity().apply("same"));
        List<String> seen = new ArrayList<>();
        Consumer<String> first = seen::add;
        first.andThen(v -> seen.add(v.toUpperCase())).accept("q");
        out("consumers " + seen);
        // files
        try {
            Path dir = Paths.get("conformance-tmp");
            Files.createDirectories(dir.resolve("sub"));
            Path file = dir.resolve("sub").resolve("data.txt");
            Files.writeString(file, "line one\nline two\n");
            out("files " + Files.exists(file) + " " + Files.readAllLines(file) + " " + Files.size(file) + " " + file.getFileName() + " " + file.getParent().getFileName());
            try (BufferedWriter writer = Files.newBufferedWriter(dir.resolve("w.txt"))) { writer.write("alpha"); writer.newLine(); writer.write("beta"); }
            try (BufferedReader reader = Files.newBufferedReader(dir.resolve("w.txt"))) { out("reader " + reader.readLine() + "|" + reader.readLine() + "|" + reader.readLine()); }
            File legacy = new File(dir.toFile(), "legacy.txt");
            try (FileWriter writer = new FileWriter(legacy)) { writer.write("old"); }
            out("file " + legacy.exists() + " " + legacy.getName() + " " + legacy.length() + " " + new File("conformance-tmp/missing").exists());
            try { Files.readString(dir.resolve("nope")); } catch (IOException e) { out("missing file " + e.getClass().getSimpleName()); }
            Files.delete(file); Files.delete(dir.resolve("w.txt")); legacy.delete(); Files.delete(dir.resolve("sub")); Files.delete(dir);
            out("cleaned " + Files.exists(dir));
        } catch (IOException e) { out("io failed " + e); }
        StringWriter text = new StringWriter(); PrintWriter print = new PrintWriter(text); print.print("p"); print.println(42); print.flush();
        out("printwriter " + text.toString().trim());
        out("properties " + System.getProperty("line.separator").length() + " " + System.getProperty("nope", "fallback") + " " + System.getProperty("file.separator"));
        StringBuilder target = new StringBuilder();
        try {
            Appendable appendable = target;
            appendable.append(',').append("ab").append("xyz", 1, 2);
            Writer custom = new Writer() {
                public void write(char[] chars, int offset, int length) { target.append(chars, offset, length); }
                public void flush() {}
                public void close() {}
            };
            custom.write("5");
            custom.write('!');
            custom.append("q").append('r');
            custom.write("hello", 1, 3);
        } catch (IOException e) { out("append failed"); }
        CharSequence sequence = new CharSequence() {
            public int length() { return 3; }
            public char charAt(int index) { return (char) ('a' + index); }
            public CharSequence subSequence(int start, int end) { return "abc".substring(start, end); }
            public String toString() { return "abc"; }
        };
        target.append(sequence, 1, 3).append('|').append(sequence);
        out("appendable " + target);
        java.time.Duration span = java.time.Duration.ofMinutes(90).plusSeconds(5).plusMillis(250);
        out("duration " + span + " " + span.toMillis() + " " + span.toHours() + " " + java.time.Duration.ZERO + " " + java.time.Duration.ofSeconds(-1, 500_000_000) + " " + span.compareTo(java.time.Duration.ofHours(1)));
        java.time.Instant moment = java.time.Instant.ofEpochMilli(1_765_300_000_123L);
        out("instant " + moment + " " + moment.plusSeconds(60).toEpochMilli() + " " + java.time.Instant.ofEpochSecond(0) + " " + moment.isBefore(moment.plusMillis(1)));
        java.time.LocalDateTime local = java.time.LocalDateTime.ofEpochSecond(1_765_300_000L, 0, java.time.ZoneOffset.UTC);
        out("local " + local + " " + local.format(java.time.format.DateTimeFormatter.ofPattern("yyyy/MM/dd HH:mm:ss EEE MMM a")) + " " + local.getDayOfMonth());
        java.util.concurrent.atomic.AtomicIntegerFieldUpdater<Counter> updater = java.util.concurrent.atomic.AtomicIntegerFieldUpdater.newUpdater(Counter.class, "value");
        Counter counter = new Counter();
        out("updater " + updater.incrementAndGet(counter) + " " + updater.getAndAdd(counter, 5) + " " + updater.get(counter) + " " + updater.compareAndSet(counter, 6, 10) + " " + counter.value + " " + "con".concat("cat"));
        Invoker<String> invoker = (phase, callback) -> out("invoker " + phase + " " + callback);
        invoker.register("first");
        invoker.register("LATE", "second");
        out(invoker.describe());
        char[] grown = Arrays.copyOf(new char[] {'a', 'b'}, 4);
        grown[3] = 'z';
        int[] sorted = {1, 3, 5, 7, 9};
        out("arrays " + grown.length + " " + (int) grown[2] + " " + grown[3] + " " + Arrays.toString(Arrays.copyOfRange(sorted, 1, 7)) + " " + Arrays.equals(new int[] {1, 2}, new int[] {1, 2}) + " " + Arrays.binarySearch(sorted, 7) + " " + Arrays.binarySearch(sorted, 4) + " " + Arrays.hashCode(new int[] {1, 2}) + " " + Arrays.toString(Arrays.copyOf(new String[] {"q"}, 2)));
        out("duration parse " + java.time.Duration.parse("PT1H30M") + " " + java.time.Duration.parse("P2DT3.5S").toMillis() + " " + java.time.Duration.parse("-PT6H3M"));
        java.util.function.Function<String, Boolean> parser = Boolean::parseBoolean;
        java.util.function.Function<String, Character> initialOf = word -> word.charAt(0);
        Object parsed = parser.apply("true");
        Object initial = initialOf.apply("xyz");
        out("boxing lambdas " + parsed.getClass().getSimpleName() + " " + parsed + " " + initial.getClass().getSimpleName() + " " + initial + " " + "a😀b".codePoints().count());
        String haystack = "abcabcabc";
        out("indexes " + haystack.indexOf('c', 3) + " " + haystack.indexOf("bc", 5) + " " + haystack.lastIndexOf('a', 5) + " " + haystack.lastIndexOf("abc", 4) + " " + haystack.lastIndexOf('z') + " " + haystack.indexOf("", 20) + " " + haystack.lastIndexOf("c", -1));
        java.util.concurrent.CompletableFuture<String> failed = java.util.concurrent.CompletableFuture.failedFuture(new IllegalStateException("boom"));
        out("failed future " + failed.isCompletedExceptionally() + " " + failed.exceptionally(error -> "recovered " + error.getMessage()).join() + " " + failed.handle((value, error) -> value + "/" + error.getClass().getSimpleName()).join());
        try { failed.join(); } catch (java.util.concurrent.CompletionException e) { out("join threw " + e.getCause().getMessage()); }
        Properties props = new Properties(); props.setProperty("k", "v"); props.put("n", "1");
        out("props " + props.getProperty("k") + " " + props.getProperty("missing", "d") + " " + props.size());
    }

    @java.lang.annotation.Retention(java.lang.annotation.RetentionPolicy.RUNTIME)
    @interface Note { String value(); int weight() default 3; }

    static class Settings {
        @Note("the name") String name = "alpha";
        @SerializedName("max_count") int maxCount = 5;
        double ratio = 0.5;
        boolean enabled = true;
        List<String> tags = new ArrayList<>(List.of("x", "y"));
        Map<String, Integer> limits = new LinkedHashMap<>(Map.of("a", 1));
        Inner inner = new Inner();
        transient int skipped = 9;
        static int shared = 1;
        Settings() {}
        int twice(int x) { return x * 2; }
    }

    static class Inner { String label = "in"; Integer count = null; }

    record Point(int x, int y) {}

    static class Counter { volatile int value; }

    interface Invoker<T> {
        void register(String phase, T callback);
        default void register(T callback) { register("DEFAULT", callback); }
        default String describe() { return "invoker"; }
    }

    enum Mode { FAST, SLOW }

    interface Listener { int handle(String name, int amount); default String tag() { return "listener"; } }

    static void ordering() {
        Map<String, Integer> hash = new HashMap<>();
        for (String word : new String[] { "zebra", "apple", "mango", "kiwi", "banana", "cherry", "date", "fig", "grape", "lemon", "lime", "melon", "nut", "olive", "pear", "plum", "quince", "rasp" }) hash.put(word, word.length());
        out("hash map " + hash);
        out("hash keys " + hash.keySet() + " values " + hash.values());
        Set<Integer> numbers = new HashSet<>(List.of(100, 3, 17, 64, 1, 33, 1000, -5, 16));
        out("hash set " + numbers + " first " + numbers.iterator().next() + " list " + new ArrayList<>(numbers));
        Set<String> collected = java.util.stream.Stream.of("delta", "alpha", "charlie", "bravo").collect(java.util.stream.Collectors.toSet());
        out("collected " + collected + " " + java.util.stream.Stream.of("x", "yy", "zzz", "w").collect(java.util.stream.Collectors.groupingBy(String::length)));
        TreeMap<String, Integer> tree = new TreeMap<>(hash);
        out("tree " + tree.firstKey() + " " + tree.lastKey() + " " + tree.ceilingKey("m") + " " + tree.floorKey("m") + " " + tree.higherKey("lime") + " " + tree.headMap("cherry") + " " + tree.tailMap("rasp", true) + " " + tree.subMap("kiwi", "mango"));
        TreeSet<Integer> sorted = new TreeSet<>(Comparator.reverseOrder());
        sorted.addAll(numbers);
        out("tree set " + sorted + " " + sorted.first() + " " + sorted.ceiling(50) + " " + sorted.headSet(17) + " " + sorted.pollLast() + " " + sorted.descendingSet());
        Map<String, Integer> linked = new LinkedHashMap<>(hash);
        linked.keySet().removeIf(key -> key.length() > 4);
        out("linked copy " + linked + " " + hash.equals(new HashMap<>(hash)) + " " + (hash.hashCode() == new TreeMap<>(hash).hashCode()) + " " + List.of(1, 2).equals(Arrays.asList(1, 2)) + " " + List.of(1, 2).hashCode());
        out("entries " + hash.entrySet().stream().sorted(Map.Entry.comparingByValue(Comparator.reverseOrder())).limit(3).map(Map.Entry::getKey).toList() + " " + hash.entrySet().stream().min(Map.Entry.comparingByKey()).get());
        UUID offline = UUID.nameUUIDFromBytes("OfflinePlayer:Alex".getBytes(java.nio.charset.StandardCharsets.UTF_8));
        UUID made = new UUID(-1L, 5L);
        out("uuid " + offline + " " + offline.version() + " " + offline.variant() + " " + made + " " + made.getMostSignificantBits() + " " + made.compareTo(offline) + " " + offline.compareTo(made) + " " + made.hashCode());
        java.math.BigDecimal price = new java.math.BigDecimal("12.3400");
        java.math.BigInteger big = new java.math.BigInteger("123456789012345678901234567890");
        out("big " + price + " " + price.scale() + " " + price.stripTrailingZeros() + " " + price.add(new java.math.BigDecimal("0.0066")) + " " + price.multiply(java.math.BigDecimal.TEN) + " " + price.setScale(1, java.math.RoundingMode.HALF_EVEN) + " " + new java.math.BigDecimal("1E-9") + " " + new java.math.BigDecimal("123E+3").toPlainString() + " " + price.hashCode() + " " + price.equals(new java.math.BigDecimal("12.34")) + " " + price.compareTo(new java.math.BigDecimal("12.34")));
        out("big int " + big + " " + big.add(java.math.BigInteger.ONE) + " " + big.hashCode() + " " + big.toString(16) + " " + big.negate().bitLength() + " " + java.math.BigInteger.valueOf(-255).toString(2) + " " + new java.math.BigDecimal("42").intValueExact());
        int[] ints = { 5, -3, 9, 0, 2 };
        Arrays.sort(ints);
        double[] doubles = { 0.5, -0.0, 0.0, Double.NaN, -7.25 };
        Arrays.sort(doubles);
        String[] words = { "pear", "Apple", "fig", "banana" };
        Arrays.sort(words, 1, 4);
        Integer[] boxed = { 3, 1, 2 };
        Arrays.sort(boxed, Comparator.reverseOrder());
        int[][] grid = { { 1, 2 }, { 3 } };
        out("sorted " + Arrays.toString(ints) + " " + Arrays.toString(doubles) + " " + Arrays.toString(words) + " " + Arrays.toString(boxed) + " " + Arrays.deepToString(grid) + " " + new RuntimeException(new IllegalStateException("inner")).getMessage());
        out("chars " + Character.isWhitespace('\u00A0') + Character.isWhitespace('\u2003') + Character.isWhitespace('\u001C') + " " + (char) Character.toUpperCase('é') + (char) Character.toUpperCase('ß') + " " + Character.isLowSurrogate('\uDC00') + " " + Character.codePointAt("a😀", 1) + " " + Character.isJavaIdentifierStart('$') + " " + "straße".toUpperCase() + " " + Character.getNumericValue('z'));
        out("boxed hashes " + Double.valueOf(1.5).hashCode() + " " + Float.valueOf(-2.25f).hashCode() + " " + Long.valueOf(-7).hashCode() + " " + Character.valueOf('x').hashCode() + " " + Short.valueOf((short) 300).hashCode());
    }

    static void bitsAndThreads() throws Exception {
        BitSet bits = new BitSet();
        bits.set(1); bits.set(5); bits.set(64); bits.set(70, 73);
        BitSet other = (BitSet) bits.clone();
        other.clear(5); other.flip(0, 3);
        BitSet both = (BitSet) bits.clone();
        both.and(other);
        out("bits " + bits + " " + other + " " + both + " " + bits.cardinality() + " " + bits.length() + " " + bits.nextSetBit(6) + " " + bits.nextClearBit(70) + " " + bits.intersects(other) + " " + bits.equals(bits.clone()) + " " + (bits.hashCode() == ((BitSet) bits.clone()).hashCode()));
        StringBuilder order = new StringBuilder();
        Thread worker = new Thread(() -> order.append("ran "), "worker");
        Thread subclass = new Thread() { @Override public void run() { order.append("sub "); } };
        worker.start();
        worker.join();
        subclass.start();
        subclass.join();
        out("threads " + order + worker.getName() + " " + worker.isAlive());
    }

    static class Upper extends FilterWriter {
        final StringBuilder seen;
        Upper(Writer out, StringBuilder seen) { super(out); this.seen = seen; }
        @Override public void write(String text, int offset, int length) throws IOException { super.write(text.substring(offset, offset + length).toUpperCase(), 0, length); }
        @Override public void write(String text) throws IOException { write(text, 0, text.length()); }
        @Override public void close() throws IOException { seen.append("closed "); super.close(); }
    }
    static class Collecting extends Writer {
        final StringBuilder into = new StringBuilder();
        @Override public void write(char[] chars, int offset, int length) { into.append(chars, offset, length); }
        @Override public void flush() { into.append('|'); }
        @Override public void close() { into.append("#"); }
    }

    static class Counting extends FilterInputStream {
        int count;
        Counting(InputStream in) { super(in); }
        @Override public int read() throws IOException { int b = super.read(); if (b >= 0) count++; return b; }
    }
    static class Countdown extends InputStream {
        int left = 5;
        @Override public int read() { return left-- > 0 ? 'a' + left : -1; }
    }
    static class Hex extends OutputStream {
        final StringBuilder into = new StringBuilder();
        @Override public void write(int b) { into.append(Integer.toHexString(b & 0xFF)).append(' '); }
    }

    static void byteStreams() throws Exception {
        ByteArrayOutputStream raw = new ByteArrayOutputStream();
        DataOutputStream data = new DataOutputStream(raw);
        data.writeBoolean(true); data.writeByte(-2); data.writeShort(-300); data.writeChar('Z'); data.writeInt(123456789);
        data.writeLong(-9876543210L); data.writeFloat(1.5f); data.writeDouble(-0.1); data.writeUTF("héllo\u0000€"); data.writeBytes("AB");
        data.flush();
        byte[] bytes = raw.toByteArray();
        out("data out " + bytes.length + " " + data.size() + " " + Arrays.toString(Arrays.copyOf(bytes, 12)));
        DataInputStream in = new DataInputStream(new BufferedInputStream(new ByteArrayInputStream(bytes)));
        out("data in " + in.readBoolean() + " " + in.readByte() + " " + in.readShort() + " " + in.readChar() + " " + in.readInt() + " " + in.readLong() + " " + in.readFloat() + " " + in.readDouble() + " " + in.readUTF().replace((char) 0, (char) 48) + " " + in.readUnsignedByte() + " " + in.read() + " " + in.read());
        try { in.readInt(); out("no eof"); } catch (EOFException e) { out("eof " + e.getMessage()); }
        ByteArrayOutputStream zipped = new ByteArrayOutputStream();
        try (java.util.zip.GZIPOutputStream gzip = new java.util.zip.GZIPOutputStream(zipped)) {
            gzip.write("compress me compress me compress me".getBytes(java.nio.charset.StandardCharsets.UTF_8));
        }
        byte[] packed = zipped.toByteArray();
        String unpacked = new String(new java.util.zip.GZIPInputStream(new ByteArrayInputStream(packed)).readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        ByteArrayOutputStream deflated = new ByteArrayOutputStream();
        try (java.util.zip.DeflaterOutputStream deflater = new java.util.zip.DeflaterOutputStream(deflated)) { deflater.write(new byte[200]); }
        byte[] inflated = new java.util.zip.InflaterInputStream(new ByteArrayInputStream(deflated.toByteArray())).readAllBytes();
        out("zip " + (packed[0] & 0xFF) + " " + (packed[1] & 0xFF) + " " + unpacked + " " + inflated.length + " " + (deflated.toByteArray()[0] & 0xFF));
        Counting counting = new Counting(new ByteArrayInputStream("line one\nline two\n".getBytes()));
        BufferedReader reader = new BufferedReader(new InputStreamReader(new ByteArrayInputStream("ünï\ncode".getBytes(java.nio.charset.StandardCharsets.UTF_8)), java.nio.charset.StandardCharsets.UTF_8));
        int first = counting.read(); int second = counting.read();
        byte[] chunk = new byte[4];
        int got = counting.read(chunk, 0, 4);
        out("streams " + (char) first + (char) second + " " + counting.count + " " + got + " " + new String(chunk) + " " + reader.readLine() + " " + reader.readLine() + " " + new String(new Countdown().readAllBytes()));
        Hex hex = new Hex();
        DataOutputStream toHex = new DataOutputStream(hex);
        toHex.writeShort(0x1234); toHex.write(new byte[] { 1, (byte) 0xFF });
        PrintWriter printer = new PrintWriter(new OutputStreamWriter(raw = new ByteArrayOutputStream(), java.nio.charset.StandardCharsets.UTF_8));
        printer.print("π=" + 3);
        printer.flush();
        Path file = Files.createTempFile("conf", ".bin");
        try (OutputStream file_out = Files.newOutputStream(file)) { file_out.write(new byte[] { 0, 1, 2, (byte) 200 }); }
        try (DataOutputStream append = new DataOutputStream(new FileOutputStream(file.toFile(), true))) { append.writeInt(7); }
        byte[] back;
        try (InputStream file_in = Files.newInputStream(file)) { back = file_in.readAllBytes(); }
        ByteArrayInputStream marked = new ByteArrayInputStream(new byte[] { 9, 8, 7, 6 });
        marked.read(); marked.mark(10); marked.read(); marked.reset();
        out("more streams " + hex.into + raw.size() + " " + raw + " " + Arrays.toString(back) + " " + marked.read() + " " + marked.skip(5) + " " + marked.available() + " " + marked.markSupported());
        Files.delete(file);
    }

    enum Planet { MERCURY, VENUS { @Override public String toString() { return "venus!"; } }, EARTH }
    static class Spot implements Cloneable {
        int x, y;
        Spot(int x, int y) { this.x = x; this.y = y; }
        @Override public Spot clone() { try { return (Spot) super.clone(); } catch (CloneNotSupportedException e) { throw new AssertionError(e); } }
    }

    static void misc() throws Exception {
        List<String> names = new ArrayList<>(List.of("a", "b", "c", "d"));
        ListIterator<String> it = names.listIterator();
        it.next(); it.next();
        String walk = it.nextIndex() + " " + it.previousIndex() + " " + it.previous() + " " + it.hasPrevious() + " " + it.previous() + " " + it.hasPrevious();
        Enumeration<String> en = Collections.enumeration(names);
        StringBuilder listed = new StringBuilder();
        while (en.hasMoreElements()) listed.append(en.nextElement());
        Set<Planet> none = EnumSet.noneOf(Planet.class);
        none.add(Planet.EARTH);
        out("misc iter " + walk + " " + listed + " " + EnumSet.allOf(Planet.class) + " " + none + " " + Planet.VENUS.getDeclaringClass().getSimpleName() + " " + Planet.VENUS);
        Map<String, Integer> scores = new LinkedHashMap<>();
        scores.put("x", 1); scores.put("y", 2);
        Integer old = scores.replace("x", 10);
        Integer absent = scores.replace("z", 5);
        boolean swapped = scores.replace("y", 2, 20);
        boolean kept = scores.replace("y", 2, 30);
        scores.replaceAll((key, value) -> value + key.length());
        char[] chars = "--------".toCharArray();
        "hello".getChars(1, 4, chars, 2);
        String bad = "";
        try { Objects.checkIndex(5, 3); } catch (IndexOutOfBoundsException e) { bad = e.getMessage(); }
        out("misc map " + old + " " + absent + " " + swapped + " " + kept + " " + scores + " " + new String(chars) + " " + bad + " " + Objects.checkIndex(1, 3));
        List<Integer> sorted = List.of(1, 3, 5, 7, 9);
        out("misc search " + Collections.binarySearch(sorted, 7) + " " + Collections.binarySearch(sorted, 4) + " " + Collections.binarySearch(List.of(9, 5, 1), 5, Comparator.reverseOrder())
            + " " + Byte.parseByte("-12") + " " + Short.parseShort("7f", 16) + " " + Byte.compare((byte) 3, (byte) -2) + " " + Double.compare(Double.NaN, Double.POSITIVE_INFINITY) + " " + Double.compare(-0.0, 0.0) + " " + Float.compare(1f, 2f)
            + " " + Boolean.valueOf("TRUE") + " " + Integer.compareUnsigned(-1, 1) + " " + Long.toBinaryString(5) + " " + Integer.reverseBytes(1));
        Appendable appendable = new StringBuilder("a");
        appendable.append('b').append("cd").append("xefx", 1, 3);
        Spot p = new Spot(1, 2);
        Spot q = p.clone();
        q.x = 5;
        java.util.concurrent.Semaphore permits = new java.util.concurrent.Semaphore(2);
        boolean first = permits.tryAcquire(2);
        boolean second = permits.tryAcquire();
        permits.release();
        out("misc other " + appendable + " " + p.x + " " + q.x + " " + q.y + " " + first + " " + second + " " + permits.availablePermits() + " " + new java.util.concurrent.CountDownLatch(0).getCount());
    }

    static void math() {
        out("math " + Math.rint(2.5) + " " + Math.rint(-3.5) + " " + Math.round(0.49999999999999994) + " " + Math.round(-2.5) + " " + Math.round(2.5f) + " " + Math.round(Double.NaN) + " " + Math.round(1e30)
            + " " + Math.max(Double.NaN, 1) + " " + Math.max(-0.0, 0.0) + " " + Math.min(-0.0, 0.0) + " " + Math.min(1f, Float.NaN) + " " + Math.floorMod(-7L, 3L) + " " + Math.floorMod(-7L, 3) + " " + Math.floorDiv(-7L, 2L)
            + " " + Math.ceilDiv(7, 2) + " " + Math.signum(-4.0) + " " + Math.signum(-0.0) + " " + Math.hypot(3, 4) + " " + Math.cbrt(27) + " " + Math.exp(0) + " " + Math.log(1) + " " + Math.log10(1000) + " " + Math.atan(0) + " " + Math.abs(-0.0));
        String exact = "";
        try { Math.addExact(Integer.MAX_VALUE, 1); } catch (ArithmeticException e) { exact += e.getMessage() + ";"; }
        try { Math.multiplyExact(Long.MAX_VALUE, 2L); } catch (ArithmeticException e) { exact += e.getMessage() + ";"; }
        try { Math.toIntExact(1L << 40); } catch (ArithmeticException e) { exact += e.getMessage() + ";"; }
        out("math exact " + exact + " " + Math.addExact(2, 3) + " " + Math.multiplyHigh(Long.MAX_VALUE, 4L) + " " + Math.clamp(15L, 0, 10) + " " + Math.copySign(3.0, -1.0) + " " + Math.ulp(1.0) + " " + Math.nextUp(1.0f) + " " + Math.toDegrees(Math.PI) + " " + Math.toRadians(180));
    }

    static void formats() throws Exception {
        java.text.DecimalFormat money = new java.text.DecimalFormat("#,##0.00");
        java.text.DecimalFormat loose = new java.text.DecimalFormat("0.#");
        java.text.DecimalFormat percent = new java.text.DecimalFormat("0.0%");
        out("decimal " + money.format(1234567.891) + " " + money.format(-0.005) + " " + money.format(0.125) + " " + money.format(42L) + " " + loose.format(2.25) + " " + loose.format(2.35) + " " + loose.format(7.0) + " " + percent.format(0.12345) + " " + loose.format(1e-7) + " " + money.format(1e9));
        java.text.NumberFormat plain = java.text.NumberFormat.getInstance(Locale.ROOT);
        plain.setMaximumFractionDigits(1);
        java.text.DecimalFormat up = new java.text.DecimalFormat("0.0");
        up.setRoundingMode(java.math.RoundingMode.HALF_UP);
        out("number " + plain.format(98765.4321) + " " + plain.format(0.05) + " " + up.format(0.25) + " " + up.format(-0.25) + " " + new java.text.DecimalFormat("000").format(7) + " " + new java.text.DecimalFormat("#.##").format(3.14159) + " " + new java.text.DecimalFormat("#.##").format(0.0) + " " + new java.text.DecimalFormat("#.##").format(0.5) + " " + new java.text.DecimalFormat("#.##").format(-0.001));
        StringBuilder seen = new StringBuilder();
        Path file = Files.createTempFile("conf", ".txt");
        try (BufferedWriter writer = new BufferedWriter(new Upper(Files.newBufferedWriter(file), seen))) {
            writer.write("hello ");
            writer.write("filter");
            writer.newLine();
        }
        Collecting collecting = new Collecting();
        PrintWriter printer = new PrintWriter(collecting);
        printer.print("a=" + 1);
        printer.flush();
        printer.print("b");
        printer.close();
        out("writers " + Files.readString(file).trim() + " " + seen + collecting.into);
        Files.delete(file);
    }

    static void views() {
        Map<String, Integer> scores = new LinkedHashMap<>();
        scores.put("a", 1); scores.put("b", 2); scores.put("c", 3); scores.put("d", 4);
        scores.keySet().remove("a");
        scores.values().removeIf(v -> v == 3);
        for (Iterator<Map.Entry<String, Integer>> it = scores.entrySet().iterator(); it.hasNext();) { if (it.next().getKey().equals("d")) it.remove(); }
        Set<String> keys = scores.keySet();
        scores.put("z", 26);
        out("views " + scores + " " + keys + " " + keys.size() + " " + scores.values() + " " + keys.contains("z"));
        List<Integer> numbers = new ArrayList<>(List.of(1, 2, 3, 4, 5, 6));
        for (Iterator<Integer> it = numbers.iterator(); it.hasNext();) { if (it.next() % 2 == 0) it.remove(); }
        Stack<String> stack = new Stack<>();
        stack.push("x"); stack.push("y"); stack.push("z");
        out("iter remove " + numbers + " stack " + stack.pop() + " " + stack.peek() + " " + stack.search("x") + " " + stack.empty() + " " + stack);
    }

    static void proxies() throws Exception {
        bitsAndThreads(); formats(); byteStreams(); math(); misc();
        ordering();
        views();
        List<Listener> listeners = List.of((n, a) -> a * 2, (n, a) -> a + n.length());
        Listener all = (Listener) Proxy.newProxyInstance(Conformance.class.getClassLoader(), new Class<?>[] { Listener.class }, (proxy, method, arguments) -> {
            if (method.getDeclaringClass() == Object.class) return "proxy:" + method.getName();
            if (method.isDefault()) return "default " + method.getName();
            int total = 0;
            for (Listener listener : listeners) total += (Integer) method.invoke(listener, arguments);
            return total;
        });
        out("proxy " + all.handle("abc", 5) + " " + all.tag() + " " + (all instanceof Listener) + " " + Proxy.isProxyClass(all.getClass()) + " " + all.toString());
        Runnable counting = (Runnable) Proxy.newProxyInstance(null, new Class<?>[] { Runnable.class }, (proxy, method, arguments) -> { counter += 100; out("proxy run " + method.getName() + " " + (arguments == null)); return null; });
        counting.run();
    }

    static void reflection() {
        try { proxies(); } catch (Exception e) { out("proxies failed " + e); }
        Class<?> type = Settings.class;
        out("class " + type.getSimpleName() + " " + type.getName() + " " + int.class.getName() + " " + String[].class.getName() + " " + type.isInterface() + " " + Mode.class.isEnum() + " " + Point.class.isRecord());
        List<String> names = new ArrayList<>();
        for (Field field : type.getDeclaredFields()) {
            names.add(field.getName() + ":" + field.getType().getSimpleName() + (Modifier.isStatic(field.getModifiers()) ? "/static" : "") + (Modifier.isTransient(field.getModifiers()) ? "/transient" : ""));
        }
        out("fields " + names);
        try {
            Settings settings = (Settings) type.getDeclaredConstructor().newInstance();
            Field name = type.getDeclaredField("name");
            name.setAccessible(true);
            out("field get " + name.get(settings) + " " + name.getAnnotation(Note.class).value() + " " + name.getAnnotation(Note.class).weight() + " " + name.isAnnotationPresent(Note.class));
            name.set(settings, "beta");
            Field count = type.getDeclaredField("maxCount");
            count.setInt(settings, 7);
            out("field set " + settings.name + " " + settings.maxCount + " " + count.get(settings).getClass().getSimpleName());
            Field tags = type.getDeclaredField("tags");
            ParameterizedType generic = (ParameterizedType) tags.getGenericType();
            out("generic " + generic.getRawType() + " " + Arrays.toString(generic.getActualTypeArguments()) + " " + type.getDeclaredField("limits").getGenericType().getTypeName());
            Method twice = type.getDeclaredMethod("twice", int.class);
            out("method " + twice.getName() + " " + twice.invoke(settings, 21) + " " + twice.getReturnType() + " " + twice.getParameterCount());
            try { type.getDeclaredField("missing"); } catch (NoSuchFieldException e) { out("no such field " + e.getMessage()); }
            out("enum constants " + Arrays.toString(Mode.class.getEnumConstants()));
            RecordComponent[] parts = Point.class.getRecordComponents();
            out("record " + parts.length + " " + parts[0].getName() + " " + parts[1].getType() + " " + parts[0].getAccessor().invoke(new Point(3, 4)));
            out("forName " + Class.forName("java.lang.String").getSimpleName() + " " + Class.forName("conf.Conformance$Settings").getSimpleName());
            try { Class.forName("com.example.Missing"); } catch (ClassNotFoundException e) { out("not found " + e.getMessage()); }
            out("assignable " + Number.class.isAssignableFrom(Integer.class) + " " + Integer.class.isAssignableFrom(Number.class) + " " + CharSequence.class.isInstance("s") + " " + Object.class.getSuperclass() + " " + Settings.class.getSuperclass().getSimpleName());
        } catch (ReflectiveOperationException e) {
            out("reflection failed " + e);
        }
        Object array = java.lang.reflect.Array.newInstance(int.class, 3);
        java.lang.reflect.Array.set(array, 1, 42);
        out("array " + java.lang.reflect.Array.getLength(array) + " " + java.lang.reflect.Array.get(array, 1));
    }

    static void gson() {
        Gson gson = new GsonBuilder().create();
        String json = gson.toJson(new Settings());
        out("gson to " + json);
        Settings back = gson.fromJson("{\"name\":\"from json\",\"max_count\":11,\"tags\":[\"p\"],\"limits\":{\"z\":26},\"inner\":{\"label\":\"deep\",\"count\":4}}", Settings.class);
        out("gson from " + back.name + " " + back.maxCount + " " + back.ratio + " " + back.tags + " " + back.limits + " " + back.inner.label + " " + back.inner.count);
        List<Integer> numbers = gson.fromJson("[1, 2, null, 4]", new TypeToken<List<Integer>>() {}.getType());
        out("gson generic " + numbers);
        JsonObject tree = JsonParser.parseString("{\"a\": [1, 2.5, \"s\", null, true], \"b\": {\"c\": null}}").getAsJsonObject();
        out("gson tree " + tree.get("a").getAsJsonArray().size() + " " + tree.get("a").getAsJsonArray().get(1).getAsDouble() + " " + tree.getAsJsonObject("b").get("c").isJsonNull() + " " + tree);
        Map<String, String> lang = gson.fromJson("{\"key.one\": \"One\", \"key.two\": null}", new TypeToken<Map<String, String>>() {}.getType());
        out("gson map " + lang);
        out("gson pretty " + new GsonBuilder().setPrettyPrinting().create().toJson(Map.of("k", 1)).replace("\n", "|"));
        try { gson.fromJson("{bad", Settings.class); } catch (JsonSyntaxException e) { out("gson error " + e.getClass().getSimpleName()); }
    }

    static String table(int k) { switch (k) { case 1: return "one"; case 2: return "two"; case 3: return "three"; case 4: return "four"; case 5: return "five"; default: return "many"; } }
    static int lookup(int k) { switch (k) { case -3: return 30; case 100: return 1; case 1000: return 2; default: return 0; } }
    static int strings(String s) { return switch (s) { case "apple" -> 1; case "pear", "fig" -> 2; case "Aa" -> 3; case "BB" -> 4; default -> 0; }; }
    static String colorName(Color c) { return switch (c) { case RED -> "r"; case GREEN -> "g"; case BLUE -> "b"; }; }
    static String describe(Object o) {
        return switch (o) {
            case Circle circle when circle.r() > 1 -> "big circle " + circle.area();
            case Circle circle -> "circle";
            case Rect(int w, int h) -> "rect " + (w * h);
            case String str -> "string of " + str.length();
            case Integer i -> "int " + (i + 1);
            case null -> "null!";
            default -> "other";
        };
    }
    static String safeDivide(int a, int b) { try { return "" + (a / b); } catch (ArithmeticException e) { return "err:" + e.getMessage(); } }
    static int withFinally(boolean fail) { try { counter++; if (fail) throw new IllegalArgumentException("x"); return 1; } catch (IllegalArgumentException e) { return 2; } finally { counter += 10; } }
    static void nested(int depth) { try { if (depth == 0) throw new IllegalStateException("bottom"); nested(depth - 1); } finally { counter++; } }
    static <A, B, C> Function<A, C> compose(Function<B, C> f, Function<A, B> g) { return x -> f.apply(g.apply(x)); }
    static int fib(int n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); }
    static long factorial(int n) { long r = 1; for (int i = 2; i <= n; i++) r *= i; return r; }
}
