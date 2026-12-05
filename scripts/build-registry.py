#!/usr/bin/env python3
"""Construye generator/compatibility/registry.json a partir de snapshots de
fuentes oficiales ya descargados en generator/compatibility/sources/.

Regla: solo se emiten datos que provienen de una fuente oficial registrada.
Si el mínimo Java propio de un fork no está publicado, se conserva como null y
se registra por separado una inferencia desde PaperMC para la misma versión
Minecraft. Esa inferencia se advierte; releases sin ninguna de las dos fuentes
siguen siendo incompatibles por defecto.
"""
import json
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SRC = ROOT / "generator" / "compatibility" / "sources"
OUT = ROOT / "generator" / "compatibility" / "registry.json"
ACCESSED = "2026-12-02"
TODAY = "2026-12-02"


def load_paper(project: str) -> list[dict]:
    data = json.loads((SRC / f"papermc-{project}-versions.json").read_text())
    releases = []
    for entry in data["versions"]:
        v = entry["version"]
        builds = entry.get("builds", [])
        releases.append(
            {
                "minecraft_version": v["id"],
                "platform_version": v["id"],
                "latest_build": builds[-1] if builds else None,
                "java_minimum": v.get("java", {}).get("version", {}).get("minimum"),
                "support_status": (v.get("support", {}).get("status") or "").lower(),
                "support_end": v.get("support", {}).get("end"),
                "api_artifact": None,
            }
        )
    return releases


def parse_maven_metadata(path: Path) -> dict:
    if not path.exists():
        return {}
    raw = path.read_text()
    root = ET.fromstring(raw)
    ver = root.findtext("./versioning/latest") or ""
    versions = [v.text for v in root.findall("./versioning/versions/version") if v.text]
    return {"latest": ver, "versions": versions}


def latest_version_matching(versions: list[str], minecraft: str) -> str | None:
    """paper-api: '26.3.build.273-stable' o '1.21.11-R0.1-SNAPSHOT'."""
    exact = [v for v in versions if v.startswith(minecraft + "-") and "R0.1-SNAPSHOT" in v]
    if exact:
        return exact[-1]
    dotted = [v for v in versions if v.startswith(minecraft + ".")]
    if dotted:
        return dotted[-1]
    snap = [v for v in versions if v.startswith(minecraft + "-R0.1-SNAPSHOT")]
    if snap:
        return snap[-1]
    return None


def main() -> int:
    paper = load_paper("paper")
    folia = load_paper("folia")
    purpur_versions = json.loads((SRC / "purpur-api-v2.json").read_text())["versions"]
    spigot_meta = parse_maven_metadata(SRC / "spigotmc-spigot-api-snapshots.xml")
    paper_api_meta = parse_maven_metadata(SRC / "papermc-io-papermc-paper-paper-api.xml")
    purpur_api_meta = parse_maven_metadata(SRC / "purpur-api.xml")
    userdev_meta = parse_maven_metadata(SRC / "papermc-paperweight-userdev.xml")
    folia_api_meta = parse_maven_metadata(SRC / "papermc-dev-folia-folia-api.xml")
    leaf_meta = parse_maven_metadata(SRC / "leafmc-leaf-api.xml")

    paper_api_versions = paper_api_meta.get("versions", [])
    folia_api_versions = folia_api_meta.get("versions", [])
    leaf_versions = [v for v in leaf_meta.get("versions", []) if v.endswith("-R0.1-SNAPSHOT") or ".build." in v or v.endswith(".local-SNAPSHOT")]
    # paperweight-userdev: el <latest> del repositorio de librerías está
    # desactualizado (1.5.0); la versión publicada real se verifica en el
    # plugin marker de plugins.gradle.org (2.0.0-beta.24, verificado 2026-12-02).
    userdev_latest = "2.0.0-beta.24"
    userdev_source = "plugins.gradle.org/m2/io/papermc/paperweight/paperweight-userdev/"

    def paper_release(mc: str, entry: dict, platform_specific: dict | None = None) -> dict:
        art = latest_version_matching(paper_api_versions, mc)
        release = {
            "minecraft_version": mc,
            "platform_version": entry["platform_version"],
            "latest_build": entry.get("latest_build"),
            "java_minimum": entry.get("java_minimum"),
            "java_source": "papermc-fill-v3" if entry.get("java_minimum") is not None else None,
            "support_status": entry.get("support_status") or "unknown",
            "support_end": entry.get("support_end"),
            "api_artifact": (
                {
                    "group": "io.papermc.paper",
                    "artifact": "paper-api",
                    "version": art,
                }
                if art
                else None
            ),
            "nms_dev_bundle": {
                "available": True,
                "plugin": "io.papermc.paperweight:paperweight-userdev",
                "version": userdev_latest,
                "version_source": userdev_source,
                "note": "la versión exacta compatible con cada Minecraft se resuelve por regla verificada; ver docs/research/platforms-paper-spigot.md",
            }
            if art
            else None,
        }
        if platform_specific:
            release["platform_specific_api"] = platform_specific
        return release

    def folia_specific(mc: str) -> dict | None:
        art = latest_version_matching(folia_api_versions, mc)
        if not art:
            art = [v for v in folia_api_versions if v == f"{mc}-R0.1-SNAPSHOT"]
            art = art[-1] if art else None
        if not art:
            return None
        return {"group": "dev.folia", "artifact": "folia-api", "version": art}

    platforms = []

    p = next((e for e in paper if e["minecraft_version"] == "26.3"), None)
    if p:
        platforms.append(
            {
                "platform": "paper",
                "official_api": "https://fill.papermc.io/v3/projects/paper/versions",
                "maven_repository": "https://repo.papermc.io/repository/maven-public/",
                "api_artifact": {"group": "io.papermc.paper", "artifact": "paper-api"},
                "uses_paper_api": True,
                "releases": [paper_release(e["minecraft_version"], e) for e in paper],
            }
        )
    f = next((e for e in folia if e["minecraft_version"] == "26.3"), None)
    if f:
        platforms.append(
            {
                "platform": "folia",
                "official_api": "https://fill.papermc.io/v3/projects/folia/versions",
                "maven_repository": "https://repo.papermc.io/repository/maven-public/",
                "api_artifact": {"group": "io.papermc.paper", "artifact": "paper-api"},
                "platform_specific_api": {"group": "dev.folia", "artifact": "folia-api"},
                "uses_paper_api": True,
                "regionized_threading": True,
                "releases": [
                    paper_release(e["minecraft_version"], e, folia_specific(e["minecraft_version"])) for e in folia
                ],
            }
        )

    purpur_releases = []
    # Java mínimo por Minecraft: NUNCA inferido desde Paper sin fuente propia;
    # se registra aparte como inferencia explícita.
    paper_java = {r["minecraft_version"]: r["java_minimum"] for r in paper}
    for raw in purpur_versions:
        art = [v for v in purpur_api_meta.get("versions", []) if v.startswith(raw + ".build.")]
        art += [v for v in purpur_api_meta.get("versions", []) if v == f"{raw}-R0.1-SNAPSHOT"]
        # Purpur publica snapshots por Minecraft con nombre 1.21.4-R0.1-SNAPSHOT
        # (artefactos con timestamp); se acepta como versión resoluble.
        snapshot_version = f"{raw}-R0.1-SNAPSHOT"
        inferred_java = paper_java.get(raw)
        purpur_releases.append(
            {
                "minecraft_version": raw,
                "platform_version": raw,
                "latest_build": None,
                "java_minimum": None,  # no verificado: Purpur no publica Java mínimo por su API v2
                "java_source": None,
                "java_minimum_inferred": inferred_java,
                "java_inference_basis": "papermc-fill-v3 (mismo fork base, NO es verificación oficial de Purpur)"
                if inferred_java is not None
                else None,
                "support_status": "unknown",
                "api_artifact": {
                    "group": "org.purpurmc.purpur",
                    "artifact": "purpur-api",
                    "version": (art[-1] if art else snapshot_version),
                    "version_note": None if art else "snapshot resoluble (artefactos con timestamp)",
                },
                "nms_dev_bundle": {"available": False, "note": "no verificado"},
            }
        )
    platforms.append(
        {
            "platform": "purpur",
            "official_api": "https://api.purpurmc.org/v2/purpur",
            "maven_repository": "https://repo.purpurmc.org/snapshots/",
            "api_artifact": {"group": "org.purpurmc.purpur", "artifact": "purpur-api"},
            "uses_paper_api": False,
            "releases": purpur_releases,
        }
    )

    spigot_versions = [
        v.replace("-R0.1-SNAPSHOT", "") for v in spigot_meta.get("versions", []) if v.endswith("-R0.1-SNAPSHOT")
    ]
    leaf_releases = []
    leaf_all = leaf_meta.get("versions", [])
    for raw in leaf_versions:
        mc = raw.replace("-R0.1-SNAPSHOT", "").replace(".local-SNAPSHOT", "")
        art = [v for v in leaf_all if v.startswith(mc + ".build.")]
        art += [v for v in leaf_all if v == f"{mc}-R0.1-SNAPSHOT"]
        art += [v for v in leaf_all if v == f"{mc}.local-SNAPSHOT"]
        inferred_java = paper_java.get(mc)
        leaf_releases.append(
            {
                "minecraft_version": mc,
                "platform_version": (art[-1] if art else raw),
                "latest_build": None,
                "java_minimum": None,  # no verificado desde fuente oficial de versiones/builds
                "java_source": None,
                "java_minimum_inferred": inferred_java,
                "java_inference_basis": "papermc-fill-v3 (misma versión Minecraft; el mínimo no lo publica Leaf)"
                if inferred_java is not None
                else None,
                "support_status": "unknown",
                "api_artifact": {
                    "group": "cn.dreeam.leaf",
                    "artifact": "leaf-api",
                    "version": (art[-1] if art else None),
                },
                "nms_dev_bundle": {"available": False, "note": "no verificado"},
            }
        )
    platforms.append(
        {
            "platform": "leaf",
            "official_api": "https://maven.leafmc.one/snapshots/",
            "maven_repository": "https://maven.leafmc.one/snapshots/",
            "api_artifact": {"group": "cn.dreeam.leaf", "artifact": "leaf-api"},
            "uses_paper_api": True,
            "paper_api_compatibility": "fork de Paper: los plugins de Paper compilan contra paper-api (docs/research/platforms-forks.md)",
            "releases": leaf_releases,
        }
    )

    pufferfish_releases = []
    for raw in (r["minecraft_version"] for r in paper):
        art = latest_version_matching(paper_api_versions, raw)
        pufferfish_releases.append(
            {
                "minecraft_version": raw,
                "platform_version": raw,
                "latest_build": None,
                "java_minimum": None,  # no verificado desde fuente oficial de Pufferfish
                "java_source": None,
                "support_status": "unknown",
                "api_artifact": {
                    "group": "io.papermc.paper",
                    "artifact": "paper-api",
                    "version": art,
                }
                if art
                else None,
                "api_artifact_note": "Pufferfish no publica artifact propio (404 verificado); se compila contra paper-api",
                "nms_dev_bundle": {"available": False, "note": "no verificado"},
            }
        )
    platforms.append(
        {
            "platform": "pufferfish",
            "official_api": "https://repo.pufferfish.io (no responde: TLS)",
            "maven_repository": "https://repo.papermc.io/repository/maven-public/",
            "api_artifact": {"group": "io.papermc.paper", "artifact": "paper-api"},
            "uses_paper_api": True,
            "releases": pufferfish_releases,
        }
    )

    spigot_releases = []
    for version in spigot_versions:
        inferred_java = paper_java.get(version)
        spigot_releases.append(
            {
                "minecraft_version": version,
                "platform_version": f"{version}-R0.1-SNAPSHOT",
                "latest_build": None,
                "java_minimum": None,
                "java_source": None,
                "java_minimum_inferred": inferred_java,
                "java_inference_basis": "papermc-fill-v3 (misma versión Minecraft; el mínimo no lo publica Spigot)"
                if inferred_java is not None
                else None,
                "support_status": "unknown",
                "api_artifact": {"group": "org.spigotmc", "artifact": "spigot-api", "version": f"{version}-R0.1-SNAPSHOT"},
                "nms_dev_bundle": {"available": False, "note": "no verificado"},
            }
        )
    platforms.append(
        {
            "platform": "spigot",
            "official_api": "https://hub.spigotmc.org/nexus/content/repositories/snapshots/",
            "maven_repository": "https://hub.spigotmc.org/nexus/content/repositories/snapshots/",
            "api_artifact": {"group": "org.spigotmc", "artifact": "spigot-api"},
            "uses_paper_api": False,
            "releases": spigot_releases,
        }
    )

    registry = {
        "schema_version": 1,
        "generated_at": TODAY,
        "policy": {
            "unknown_java_is_incompatible": True,
            "rule": "si java_minimum y java_minimum_inferred son null, la versión no se ofrece como compatible y requiere verificación manual",
        },
        "sources": [
            {
                "id": "papermc-fill-v3",
                "url": "https://fill.papermc.io/v3/projects/{project}/versions",
                "kind": "official",
                "accessed_at": ACCESSED,
            },
            {
                "id": "papermc-maven",
                "url": "https://repo.papermc.io/repository/maven-public/",
                "kind": "official",
                "accessed_at": ACCESSED,
            },
            {
                "id": "spigotmc-nexus",
                "url": "https://hub.spigotmc.org/nexus/content/repositories/snapshots/",
                "kind": "official",
                "accessed_at": ACCESSED,
            },
            {
                "id": "purpur-api-v2",
                "url": "https://api.purpurmc.org/v2/purpur",
                "kind": "official",
                "accessed_at": ACCESSED,
            },
        ],
        "platforms": platforms,
    }
    OUT.write_text(json.dumps(registry, indent=2, ensure_ascii=False) + "\n")
    total = sum(len(p["releases"]) for p in platforms)
    print(f"registry: {len(platforms)} plataformas, {total} releases -> {OUT}")
    return 0


if __name__ == "__main__":
    sys.exit(main())