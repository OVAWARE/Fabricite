package bench;

import java.util.*;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.mojang.serialization.Codec;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import net.minecraft.core.BlockPos;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.ListTag;
import net.minecraft.nbt.NbtOps;
import net.minecraft.nbt.StringTag;
import net.minecraft.nbt.Tag;

/** Workloads typical of server mods, timed the same way on the JVM and converted. */
public class Bench implements net.fabricmc.api.ModInitializer {
    record Home(String name, BlockPos pos, int uses) {
        static final Codec<Home> CODEC = RecordCodecBuilder.create(i -> i.group(
            Codec.STRING.fieldOf("name").forGetter(Home::name),
            BlockPos.CODEC.fieldOf("pos").forGetter(Home::pos),
            Codec.INT.fieldOf("uses").forGetter(Home::uses)
        ).apply(i, Home::new));
    }

    static class PlayerData {
        String name = "Alex";
        int level = 7;
        List<String> homes = new ArrayList<>(List.of("base", "farm", "nether"));
        Map<String, Double> stats = new LinkedHashMap<>(Map.of("kills", 12.0, "deaths", 3.0));
    }

    static long sink;

    static long arithmetic(int rounds) {
        long hash = 17;
        for (int i = 0; i < rounds; i++) {
            hash = hash * 31 + (i ^ (i >>> 3));
            hash ^= hash >>> 17;
        }
        return hash;
    }

    static long collections(int rounds) {
        long total = 0;
        for (int r = 0; r < rounds; r++) {
            Map<UUID, Integer> scores = new HashMap<>();
            List<Integer> values = new ArrayList<>();
            for (int i = 0; i < 100; i++) {
                scores.put(new UUID(r, i), i * 3);
                values.add(i * 7 % 13);
            }
            Collections.sort(values);
            for (int value : scores.values()) total += value;
            total += values.get(50);
        }
        return total;
    }

    static long strings(int rounds) {
        long total = 0;
        for (int r = 0; r < rounds; r++) {
            StringBuilder builder = new StringBuilder();
            for (int i = 0; i < 20; i++) builder.append("player").append(i).append(':').append(i * 1.5).append(';');
            String text = builder.toString();
            total += text.split(";").length + text.indexOf("player19") + text.toUpperCase().hashCode();
        }
        return total;
    }

    static long gson(int rounds) {
        Gson gson = new GsonBuilder().create();
        long total = 0;
        for (int r = 0; r < rounds; r++) {
            String json = gson.toJson(new PlayerData());
            PlayerData back = gson.fromJson(json, PlayerData.class);
            total += json.length() + back.homes.size();
        }
        return total;
    }

    static long nbt(int rounds) {
        long total = 0;
        for (int r = 0; r < rounds; r++) {
            CompoundTag tag = new CompoundTag();
            ListTag list = new ListTag();
            for (int i = 0; i < 10; i++) {
                Tag encoded = Home.CODEC.encodeStart(NbtOps.INSTANCE, new Home("home" + i, new BlockPos(i, 64, -i), i)).getOrThrow();
                list.add(encoded);
            }
            tag.put("homes", list);
            tag.putString("owner", "Alex");
            for (Tag home : tag.getListOrEmpty("homes")) {
                total += Home.CODEC.parse(NbtOps.INSTANCE, home).getOrThrow().uses();
            }
            total += tag.toString().length();
        }
        return total;
    }

    static void time(String name, int rounds, java.util.function.IntToLongFunction work) {
        work.applyAsLong(Math.max(1, rounds / 10));
        long start = System.nanoTime();
        sink += work.applyAsLong(rounds);
        long micros = (System.nanoTime() - start) / 1000;
        System.out.println("bench " + name + " " + rounds + " rounds: " + micros / 1000 + " ms");
    }

    public static void run() {
        time("arithmetic", 5_000_000, Bench::arithmetic);
        time("collections", 2_000, Bench::collections);
        time("strings", 5_000, Bench::strings);
        time("gson", 2_000, Bench::gson);
        time("nbt-codecs", 500, Bench::nbt);
        System.out.println("bench done " + (sink != 0));
    }

    @Override
    public void onInitialize() { run(); }

    public static void main(String[] args) { run(); }
}
