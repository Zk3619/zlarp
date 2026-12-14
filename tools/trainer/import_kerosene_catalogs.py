#!/usr/bin/env python3
"""Convert Kerosene's public model catalogs to zlarp trainer data files."""

from __future__ import annotations

import argparse
from pathlib import Path

MASK64 = (1 << 64) - 1


def fmix64(value: int) -> int:
    value ^= value >> 33
    value = value * 0xFF51AFD7ED558CCD & MASK64
    value ^= value >> 33
    value = value * 0xC4CEB9FE1A85EC53 & MASK64
    value ^= value >> 33
    return value


def model_key(name: str) -> int:
    """Kerosene's model key: low half of MurmurHash3 x64_128(seed=0)."""
    data = name.lower().encode("utf-8")
    c1, c2 = 0x87C37B91114253D5, 0x4CF5AD432745937F
    h1 = h2 = 0
    blocks = len(data) // 16
    for block in range(blocks):
        i = block * 16
        k1 = int.from_bytes(data[i : i + 8], "little")
        k2 = int.from_bytes(data[i + 8 : i + 16], "little")
        k1 = k1 * c1 & MASK64
        k1 = ((k1 << 31) | (k1 >> 33)) & MASK64
        k1 = k1 * c2 & MASK64
        h1 ^= k1
        h1 = ((h1 << 27) | (h1 >> 37)) & MASK64
        h1 = ((h1 + h2) * 5 + 0x52DCE729) & MASK64
        k2 = k2 * c2 & MASK64
        k2 = ((k2 << 33) | (k2 >> 31)) & MASK64
        k2 = k2 * c1 & MASK64
        h2 ^= k2
        h2 = ((h2 << 31) | (h2 >> 33)) & MASK64
        h2 = ((h2 + h1) * 5 + 0x38495AB5) & MASK64

    tail = data[blocks * 16 :]
    k1 = int.from_bytes(tail[:8], "little") if tail else 0
    k2 = int.from_bytes(tail[8:], "little") if len(tail) > 8 else 0
    if len(tail) > 8:
        k2 = k2 * c2 & MASK64
        k2 = ((k2 << 33) | (k2 >> 31)) & MASK64
        k2 = k2 * c1 & MASK64
        h2 ^= k2
    if tail:
        k1 = k1 * c1 & MASK64
        k1 = ((k1 << 31) | (k1 >> 33)) & MASK64
        k1 = k1 * c2 & MASK64
        h1 ^= k1

    h1 ^= len(data)
    h2 ^= len(data)
    h1 = (h1 + h2) & MASK64
    h2 = (h2 + h1) & MASK64
    h1 = fmix64(h1)
    h2 = fmix64(h2)
    h1 = (h1 + h2) & MASK64
    h2 = (h2 + h1) & MASK64
    return h1


def rows(path: Path):
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        parts = line.split("|")
        if len(parts) < 2:
            raise ValueError(f"malformed catalog row in {path}: {line}")
        category, model = parts[0].strip(), parts[1].strip()
        explicit = None
        if len(parts) > 2 and parts[2].startswith("0x"):
            explicit = int(parts[2], 16)
        options = "|".join(parts[3:] if explicit is not None else parts[2:])
        display = model
        for option in options.split(";"):
            if option.strip().startswith("name="):
                display = option.strip()[5:]
        yield category, model, explicit or model_key(model), display, options


def convert(source: Path, output: Path) -> None:
    vehicle_rows = list(rows(source / "data" / "vehicles.txt"))
    vehicles: dict[str, tuple[str, str, int]] = {}
    presets: set[tuple[int, str, int]] = set()
    for category, model, key, display, options in vehicle_rows:
        vehicles.setdefault(model.casefold(), (category, model, key))
        if "presets=" in options:
            values = options.split("presets=", 1)[1].split(";", 1)[0]
            for preset in filter(None, (v.strip() for v in values.split(","))):
                presets.add((key, display, int(preset, 16)))

    if len(vehicles) != 327:
        raise ValueError(f"expected 327 distinct vehicles, found {len(vehicles)}")
    if model_key("player_story000_00") != 0x6B13B6B43F959856:
        raise ValueError("MurmurHash3 implementation failed the confirmed protagonist key")

    vehicle_lines = [
        "# Generated from Kerosene data/vehicles.txt. Do not edit by hand.",
        "# hash model 1 category=<category>; model names remain game model identifiers.",
    ]
    for category, model, key in sorted(vehicles.values(), key=lambda item: item[1]):
        vehicle_lines.append(f"{key:016x} {model} 1 category={category.replace(' ', '_')}")
    (output / "vehicles.txt").write_text("\n".join(vehicle_lines) + "\n", encoding="utf-8")

    preset_lines = [
        "# Generated from Kerosene data/vehicles.txt; vehicle preset hashes are game data.",
        "# vehicle-model-hash<TAB>preset<TAB>display name<TAB>preset hash",
    ]
    for model_hash, name, preset_hash in sorted(presets):
        preset_lines.append(f"{model_hash:016x}\tpreset\t{name}\t{preset_hash:08x}")
    (output / "vehicle-presets.tsv").write_text("\n".join(preset_lines) + "\n", encoding="utf-8")

    ped_rows = list(rows(source / "data" / "peds.txt"))
    # 0.12.0: 2,540 peds in 27 categories (the 2,535 of 0.11.1 plus 5 more models, recategorised).
    if len(ped_rows) != 2540:
        raise ValueError(f"expected 2540 peds, found {len(ped_rows)}")
    ped_lines = [
        "# Generated from Kerosene data/peds.txt. Do not edit by hand.",
        "# hash<TAB>category path<TAB>model name<TAB>display name",
    ]
    for category, model, key, display, _ in sorted(ped_rows, key=lambda item: (item[0], item[3], item[1])):
        ped_lines.append(f"{key:016x}\t{category}\t{model}\t{display}")
    (output / "ped-models.tsv").write_text("\n".join(ped_lines) + "\n", encoding="utf-8")
    print(f"vehicles={len(vehicles)} peds={len(ped_rows)} presets={len(presets)}")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-root", type=Path, required=True, help="Kerosene source checkout")
    parser.add_argument(
        "--output-dir",
        type=Path,
        default=Path(__file__).resolve().parents[2] / "crates" / "larp-trainer" / "data",
    )
    args = parser.parse_args()
    args.output_dir.mkdir(parents=True, exist_ok=True)
    convert(args.source_root, args.output_dir)


if __name__ == "__main__":
    main()
