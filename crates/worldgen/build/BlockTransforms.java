import java.io.BufferedOutputStream;
import java.io.DataOutputStream;
import java.io.BufferedWriter;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.world.level.block.FallingBlock;
import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Mirror;
import net.minecraft.world.level.block.Rotation;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.EntityBlock;
import net.minecraft.world.level.block.LiquidBlockContainer;
import net.minecraft.world.level.block.entity.BlockEntity;
import net.minecraft.world.level.LevelAccessor;
import net.minecraft.world.level.material.FluidState;
import net.minecraft.world.RandomizableContainer;
import net.minecraft.core.BlockPos;
import java.util.Set;
import java.util.TreeSet;

public class BlockTransforms {
    static String liquidKind(Block block) throws Exception {
        // A mod's block (modded builds run this on the converted game) is judged by the vanilla class it builds on:
        // what the mod adds is its own code, run as the mod's hook rather than by a ported rule. A block whose vanilla
        // class takes no liquid keeps itself as it is.
        Class<?> vanilla = block.getClass();
        while (!vanilla.getName().startsWith("net.minecraft.")) {
            vanilla = vanilla.getSuperclass();
        }
        Class<?> declaring;
        try {
            declaring = vanilla.getMethod("placeLiquid", LevelAccessor.class, BlockPos.class, BlockState.class, FluidState.class).getDeclaringClass();
        } catch (NoSuchMethodException none) {
            return "inert";
        }
        return switch (declaring.getSimpleName()) {
            case "SimpleWaterloggedBlock", "DriedGhastBlock" -> "waterlogged";
            case "SlabBlock" -> "slab";
            case "CampfireBlock", "CandleBlock" -> "unlit";
            case "KelpBlock", "KelpPlantBlock", "SeagrassBlock", "TallSeagrassBlock" -> "inert";
            default -> throw new IllegalStateException(block + " fills with liquid through " + declaring + ", which isn't ported");
        };
    }

    public static void main(String[] args) throws Exception {
        SharedConstants.tryDetectVersion();
        Bootstrap.bootStrap();
        try (DataOutputStream out = new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(Path.of(args[0]))))) {
            for (int id = 0; id < Block.BLOCK_STATE_REGISTRY.size(); id++) {
                BlockState state = Block.BLOCK_STATE_REGISTRY.byId(id);
                BlockState[] transformed = {
                    state.rotate(Rotation.CLOCKWISE_90),
                    state.rotate(Rotation.CLOCKWISE_180),
                    state.rotate(Rotation.COUNTERCLOCKWISE_90),
                    state.mirror(Mirror.LEFT_RIGHT),
                    state.mirror(Mirror.FRONT_BACK),
                };
                for (BlockState each : transformed) {
                    int value = Block.BLOCK_STATE_REGISTRY.getId(each);
                    out.writeByte(value & 0xFF);
                    out.writeByte(value >> 8);
                }
            }
        }
        try (DataOutputStream out = new DataOutputStream(new BufferedOutputStream(Files.newOutputStream(Path.of(args[2]))))) {
            for (int id = 0; id < Block.BLOCK_STATE_REGISTRY.size(); id++) {
                BlockState state = Block.BLOCK_STATE_REGISTRY.byId(id);
                int bits = Block.isShapeFullBlock(state.getShape(net.minecraft.world.level.EmptyBlockGetter.INSTANCE, BlockPos.ZERO)) ? 1 : 0;
                var collision = state.getCollisionShape(net.minecraft.world.level.EmptyBlockGetter.INSTANCE, BlockPos.ZERO);
                for (net.minecraft.core.Direction direction : net.minecraft.core.Direction.values()) {
                    if (Block.isFaceFull(collision, direction)) {
                        bits |= 2 << direction.ordinal();
                    }
                }
                out.writeByte(bits);
            }
        }
        try (BufferedWriter out = Files.newBufferedWriter(Path.of(args[1]), StandardCharsets.UTF_8)) {
            Set<String> randomizable = new TreeSet<>();
            for (Block block : BuiltInRegistries.BLOCK) {
                String name = BuiltInRegistries.BLOCK.getKey(block).toString();
                if (block instanceof FallingBlock) {
                    out.write("falling " + name + "\n");
                }
                if (block instanceof LiquidBlockContainer) {
                    out.write("liquid " + name + " " + liquidKind(block) + "\n");
                }
                if (block instanceof EntityBlock entityBlock && !name.equals("minecraft:vault")) {
                    BlockEntity entity = entityBlock.newBlockEntity(BlockPos.ZERO, block.defaultBlockState());
                    if (entity instanceof RandomizableContainer) {
                        randomizable.add(BuiltInRegistries.BLOCK_ENTITY_TYPE.getKey(entity.getType()).toString());
                    }
                }
            }
            for (String name : randomizable) {
                out.write("randomizable " + name + "\n");
            }
        }
    }
}
