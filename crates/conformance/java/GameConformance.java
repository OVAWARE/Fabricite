package conf;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.Optional;
import java.util.UUID;

import com.google.gson.JsonElement;
import com.mojang.serialization.Codec;
import com.mojang.serialization.JsonOps;
import com.mojang.serialization.codecs.RecordCodecBuilder;
import net.minecraft.core.BlockPos;
import net.minecraft.core.UUIDUtil;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.IntTag;
import net.minecraft.nbt.ListTag;
import net.minecraft.nbt.NbtAccounter;
import net.minecraft.nbt.NbtIo;
import net.minecraft.nbt.NbtOps;
import net.minecraft.nbt.StringTag;
import net.minecraft.nbt.Tag;
import net.minecraft.resources.Identifier;
import net.minecraft.util.Mth;
import net.minecraft.world.phys.Vec3;

/** Game classes, run against the real vanilla jar on the JVM and against Calcite's models when converted. */
public class GameConformance {
    static void out(Object line) { System.out.println(line); }

    record Home(String name, BlockPos pos, int uses, Optional<String> note) {
        static final Codec<Home> CODEC = RecordCodecBuilder.create(i -> i.group(
            Codec.STRING.fieldOf("name").forGetter(Home::name),
            BlockPos.CODEC.fieldOf("pos").forGetter(Home::pos),
            Codec.INT.optionalFieldOf("uses", 0).forGetter(Home::uses),
            Codec.STRING.optionalFieldOf("note").forGetter(Home::note)
        ).apply(i, Home::new));
    }

    public static void run() {
        nbt();
        codecs();
        vectors();
        maths();
    }

    static void nbt() {
        CompoundTag tag = new CompoundTag();
        tag.putString("name", "Alex");
        tag.putInt("level", 7);
        tag.putLong("seen", 1234567890123L);
        tag.putBoolean("op", true);
        tag.putDouble("x", 1.5);
        tag.putIntArray("ids", new int[] { 1, 2, 3 });
        ListTag list = new ListTag();
        list.add(StringTag.valueOf("a"));
        list.add(StringTag.valueOf("b"));
        tag.put("tags", list);
        CompoundTag inner = new CompoundTag();
        inner.putFloat("speed", 0.25f);
        tag.put("inner", inner);
        out("nbt " + tag.getStringOr("name", "?") + " " + tag.getIntOr("level", 0) + " " + tag.getLongOr("seen", 0) + " " + tag.getBooleanOr("op", false) + " " + tag.getInt("missing") + " " + tag.contains("inner") + " " + tag.size());
        out("nbt list " + tag.getListOrEmpty("tags").size() + " " + tag.getListOrEmpty("tags").getStringOr(1, "?") + " " + tag.getCompoundOrEmpty("inner").getFloatOr("speed", 0f));
        CompoundTag copy = tag.copy();
        copy.putInt("level", 8);
        copy.remove("x");
        out("nbt copy " + tag.getIntOr("level", 0) + " " + copy.getIntOr("level", 0) + " " + copy.contains("x") + " " + tag.equals(tag.copy()) + " " + tag.equals(copy));
        out("nbt sorted keys " + new java.util.TreeSet<>(tag.keySet()));
        out("nbt snbt " + inner + " " + list + " " + IntTag.valueOf(5));
        try {
            Path file = Files.createTempFile("conformance", ".dat");
            NbtIo.writeCompressed(tag, file);
            CompoundTag read = NbtIo.readCompressed(file, NbtAccounter.unlimitedHeap());
            out("nbt file " + read.equals(tag) + " " + read.getStringOr("name", "?") + " " + read.getListOrEmpty("tags").size());
            Files.delete(file);
            java.io.ByteArrayOutputStream raw = new java.io.ByteArrayOutputStream();
            java.io.DataOutputStream data = new java.io.DataOutputStream(raw);
            data.writeInt(0xCAFE);
            NbtIo.write(tag, data);
            data.writeUTF("after");
            byte[] bytes = raw.toByteArray();
            java.io.DataInputStream in = new java.io.DataInputStream(new java.io.ByteArrayInputStream(bytes));
            int magic = in.readInt();
            CompoundTag streamed = NbtIo.read(in);
            out("nbt stream " + bytes.length + " " + magic + " " + streamed.equals(tag) + " " + in.readUTF() + " " + in.available());
            java.io.ByteArrayOutputStream packed = new java.io.ByteArrayOutputStream();
            NbtIo.writeCompressed(tag, packed);
            CompoundTag unpacked = NbtIo.readCompressed(new java.io.ByteArrayInputStream(packed.toByteArray()), NbtAccounter.unlimitedHeap());
            out("nbt compressed stream " + unpacked.equals(tag) + " " + (packed.toByteArray()[0] & 0xFF) + " " + (packed.toByteArray()[1] & 0xFF));
        } catch (Exception e) {
            out("nbt file failed " + e);
        }
    }

    static void codecs() {
        Identifier id = Identifier.parse("calcite:home");
        UUID uuid = new UUID(0x0123456789abcdefL, 0xfedcba9876543210L);
        BlockPos pos = new BlockPos(10, 64, -3);
        out("codec id " + Identifier.CODEC.encodeStart(NbtOps.INSTANCE, id).getOrThrow() + " " + Identifier.CODEC.encodeStart(JsonOps.INSTANCE, id).getOrThrow());
        Tag uuidTag = UUIDUtil.CODEC.encodeStart(NbtOps.INSTANCE, uuid).getOrThrow();
        out("codec uuid " + uuidTag + " " + UUIDUtil.CODEC.parse(NbtOps.INSTANCE, uuidTag).getOrThrow().equals(uuid) + " " + UUIDUtil.STRING_CODEC.encodeStart(JsonOps.INSTANCE, uuid).getOrThrow());
        Tag posTag = BlockPos.CODEC.encodeStart(NbtOps.INSTANCE, pos).getOrThrow();
        out("codec pos " + posTag + " " + BlockPos.CODEC.parse(NbtOps.INSTANCE, posTag).getOrThrow());
        Home home = new Home("base", pos, 3, Optional.empty());
        Tag homeTag = Home.CODEC.encodeStart(NbtOps.INSTANCE, home).getOrThrow();
        JsonElement homeJson = Home.CODEC.encodeStart(JsonOps.INSTANCE, home).getOrThrow();
        out("codec record nbt " + homeTag);
        out("codec record json " + homeJson);
        Home back = Home.CODEC.parse(NbtOps.INSTANCE, homeTag).getOrThrow();
        out("codec record back " + back.equals(home) + " " + Home.CODEC.parse(JsonOps.INSTANCE, homeJson).getOrThrow().equals(home));
        out("codec list " + Codec.INT.listOf().encodeStart(NbtOps.INSTANCE, List.of(1, 2, 3)).getOrThrow() + " " + Codec.STRING.listOf().encodeStart(NbtOps.INSTANCE, List.of("x", "y")).getOrThrow());
        out("codec error " + Codec.INT.parse(NbtOps.INSTANCE, StringTag.valueOf("no")).error().isPresent() + " " + Home.CODEC.parse(NbtOps.INSTANCE, new CompoundTag()).error().isPresent());
        Tag converted = JsonOps.INSTANCE.convertTo(NbtOps.INSTANCE, homeJson);
        out("codec convert " + converted);
    }

    static void vectors() {
        Vec3 a = new Vec3(1, 2, 3);
        Vec3 b = new Vec3(-2, 0.5, 4);
        out("vec " + a + " " + a.add(b) + " " + a.subtract(b) + " " + a.scale(2) + " " + a.reverse());
        out("vec math " + a.dot(b) + " " + a.cross(b) + " " + a.length() + " " + a.lengthSqr() + " " + a.distanceTo(b) + " " + a.distanceToSqr(b));
        out("vec norm " + a.normalize() + " " + a.horizontalDistance() + " " + a.multiply(2, 3, 4) + " " + a.add(1, 1, 1) + " " + a.x + " " + a.y() + " " + a.equals(new Vec3(1, 2, 3)));
        out("vec block " + Vec3.atCenterOf(new BlockPos(1, 2, 3)) + " " + Vec3.atBottomCenterOf(new BlockPos(1, 2, 3)) + " " + BlockPos.containing(a.add(0.7, -0.2, 0)));
        out("vec zero " + Vec3.ZERO + " " + Vec3.ZERO.normalize() + " " + a.closerThan(b, 4.0) + " " + a.closerThan(b, 6.0));
    }

    static void maths() {
        out("mth " + Mth.floor(-1.5) + " " + Mth.ceil(1.2) + " " + Mth.clamp(15, 0, 10) + " " + Mth.lerp(0.25, 0.0, 8.0) + " " + Mth.wrapDegrees(370f) + " " + Mth.sqrt(16f) + " " + Mth.abs(-3) + " " + Mth.square(1.5) + " " + Mth.positiveModulo(-7, 3));
    }
}
