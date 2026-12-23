"""Preserve available upstream license texts from the locked Cargo dependencies."""
import json
import pathlib
import shutil
import subprocess
import sys

destination = pathlib.Path(sys.argv[1])
destination.mkdir(parents=True, exist_ok=True)
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--offline", "--format-version", "1"], text=True))
index = []
for package in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
    if package["source"] is None:
        continue
    root = pathlib.Path(package["manifest_path"]).parent
    label = f'{package["name"]}-{package["version"]}'
    files = [p for p in root.iterdir() if p.is_file()
             and p.name.lower().startswith(("license", "licence", "notice", "copying"))]
    if package.get("license_file"):
        extra = root / package["license_file"]
        if extra.is_file() and extra not in files:
            files.append(extra)
    for file in files:
        target = destination / label
        target.mkdir(exist_ok=True)
        shutil.copyfile(file, target / file.name)
    index.append({"package": label, "license": package["license"],
                  "repository": package.get("repository"),
                  "files": sorted(p.name for p in files)})
(destination / "index.json").write_text(json.dumps(index, indent=2) + "\n", encoding="utf8")
