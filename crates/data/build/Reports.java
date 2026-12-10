import java.io.BufferedWriter;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Collection;
import net.minecraft.SharedConstants;
import net.minecraft.core.DefaultedRegistry;
import net.minecraft.core.MappedRegistry;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.server.Bootstrap;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.Property;

/**
 * The two datagen reports Calcite's build reads, registries.json and blocks.json, in the format of the game's own
 * RegistryDumpReport and BlockListReport. Only used for modded builds: there it runs on the converted game with the
 * mods loaded (calcite-modrun extract), so the reports list the mods' entries after vanilla's, with the ids a Fabric
 * client gives them.
 */
public class Reports {
    public static void main(String[] args) throws IOException {
        SharedConstants.tryDetectVersion();
        Bootstrap.bootStrap();
        freeze();
        write(Path.of(args[0]), registries());
        write(Path.of(args[1]), blocks());
    }

    /**
     * What the game's bootstrap does once every registry is filled: bind each entry's value, so it can be read. The
     * converted game fills only the registries its world uses, so a registry that cannot be frozen is left out of
     * the report (the build then keeps vanilla's entries for it).
     */
    static void freeze() {
        BuiltInRegistries.REGISTRY.freeze();
        for (Registry<?> registry : BuiltInRegistries.REGISTRY) {
            try {
                if (registry instanceof MappedRegistry<?> mapped) {
                    mapped.bindAllTagsToEmpty();
                }
                registry.freeze();
            } catch (RuntimeException failure) {
                System.err.println("Reports: " + registry.key().identifier() + " could not be frozen: " + failure.getMessage());
            }
        }
    }

    @SuppressWarnings({"rawtypes", "unchecked"})
    static String registries() {
        StringBuilder out = new StringBuilder("{");
        boolean firstRegistry = true;
        for (Registry<?> each : BuiltInRegistries.REGISTRY) {
            @SuppressWarnings({"rawtypes", "unchecked"})
            Registry<Object> registry = (Registry) each;
            if (registry.keySet().stream().anyMatch(key -> !registry.get(key).map(holder -> holder.isBound()).orElse(false))) {
                continue;
            }
            if (!firstRegistry) {
                out.append(',');
            }
            firstRegistry = false;
            out.append('"').append(registry.key().identifier()).append("\":{");
            if (registry instanceof DefaultedRegistry<?> defaulted) {
                out.append("\"default\":\"").append(defaulted.getDefaultKey()).append("\",");
            }
            out.append("\"entries\":{");
            boolean firstEntry = true;
            for (Identifier key : registry.keySet()) {
                if (!firstEntry) {
                    out.append(',');
                }
                firstEntry = false;
                out.append('"').append(key).append("\":{\"protocol_id\":").append(registry.getId(registry.getValue(key))).append('}');
            }
            out.append("},\"protocol_id\":").append(((Registry) BuiltInRegistries.REGISTRY).getId(each)).append('}');
        }
        return out.append('}').toString();
    }

    static String blocks() {
        StringBuilder out = new StringBuilder("{");
        boolean firstBlock = true;
        for (Block block : BuiltInRegistries.BLOCK) {
            if (!firstBlock) {
                out.append(',');
            }
            firstBlock = false;
            out.append('"').append(BuiltInRegistries.BLOCK.getKey(block)).append("\":{");
            Collection<Property<?>> properties = block.getStateDefinition().getProperties();
            if (!properties.isEmpty()) {
                out.append("\"properties\":{");
                boolean firstProperty = true;
                for (Property<?> property : properties) {
                    if (!firstProperty) {
                        out.append(',');
                    }
                    firstProperty = false;
                    out.append('"').append(property.getName()).append("\":[");
                    boolean firstValue = true;
                    for (Object value : property.getPossibleValues()) {
                        if (!firstValue) {
                            out.append(',');
                        }
                        firstValue = false;
                        out.append('"').append(name(property, value)).append('"');
                    }
                    out.append(']');
                }
                out.append("},");
            }
            out.append("\"states\":[");
            boolean firstState = true;
            for (BlockState state : block.getStateDefinition().getPossibleStates()) {
                if (!firstState) {
                    out.append(',');
                }
                firstState = false;
                out.append("{\"id\":").append(Block.getId(state));
                if (state == block.defaultBlockState()) {
                    out.append(",\"default\":true");
                }
                if (!properties.isEmpty()) {
                    out.append(",\"properties\":{");
                    boolean firstValue = true;
                    for (Property<?> property : properties) {
                        if (!firstValue) {
                            out.append(',');
                        }
                        firstValue = false;
                        out.append('"').append(property.getName()).append("\":\"").append(name(property, state.getValue(property))).append('"');
                    }
                    out.append('}');
                }
                out.append('}');
            }
            out.append("]}");
        }
        return out.append('}').toString();
    }

    @SuppressWarnings("unchecked")
    static <T extends Comparable<T>> String name(Property<T> property, Object value) {
        return property.getName((T) value);
    }

    static void write(Path path, String text) throws IOException {
        try (BufferedWriter out = Files.newBufferedWriter(path, StandardCharsets.UTF_8)) {
            out.write(text);
        }
    }
}
