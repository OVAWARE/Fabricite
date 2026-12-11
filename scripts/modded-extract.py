#!/usr/bin/env python3
"""Runs every Calcite data extractor on the converted game, as a modded build's build scripts do, without building
the server: a quick check that a mod set gets through table generation.

    scripts/modded-extract.py target/release/calcite-modrun OUT_DIR

Needs a calcite-modrun built after scripts/extractors.sh and calcite-modport converted the mods with
target/calcite-extractors.jar. Outputs go to OUT_DIR, the log (with CALCITE_TRACE) to OUT_DIR/extract.log; the lines
"X failed: ..." name the extractors that did not run.
"""
import glob
import os
import re
import subprocess
import sys

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
modrun, out = os.path.abspath(sys.argv[1]), sys.argv[2]
args = [os.path.join(root, 'crates/data/build/Reports.java'), '3', 'registries.json', 'blocks.json', 'mod_item_components.json']
for build in sorted(glob.glob(os.path.join(root, 'crates/data/build/*.rs'))):
    for found in re.finditer(r'source:\s*"([^"]+)",\s*outputs:\s*&\[([^\]]*)\]', open(build).read()):
        if 'Reports' in found.group(1):
            continue
        outputs = re.findall(r'"([^"]+)"', found.group(2))
        args += [os.path.join(root, 'crates/data', found.group(1)), str(len(outputs))] + outputs
args += [os.path.join(root, 'crates/physics/build/BlockShapes.java'), '1', 'block_shapes.json']
args += [os.path.join(root, 'crates/pathfinding/build/PathfindingBlocks.java'), '1', 'pathfinding_blocks.txt']
args += [os.path.join(root, 'crates/worldgen/build/BlockTraits.java'), '1', 'block_traits.txt']
args += [os.path.join(root, 'crates/worldgen/build/BlockTransforms.java'), '3', 'transforms.bin', 'block_classes.txt', 'state_shapes.bin']
os.makedirs(out, exist_ok=True)
with open(os.path.join(out, 'extract.log'), 'w') as log:
    code = subprocess.call([modrun, 'extract'] + args, cwd=out, stdout=log, stderr=subprocess.STDOUT, env=dict(os.environ, CALCITE_TRACE='1'))
with open(os.path.join(out, 'extract.log')) as log:
    for line in log:
        if re.match(r'^\w+ failed: ', line):
            print(line.rstrip()[:300])
sys.exit(code)
