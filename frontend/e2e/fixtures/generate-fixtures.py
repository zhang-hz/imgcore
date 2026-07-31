#!/usr/bin/env python3
# frontend/e2e/fixtures/generate-fixtures.py — 幂等生成渐变压测图（PIL）
# 用法：python3 generate-fixtures.py [--force]
# 幂等：manifest.json 中 SHA-256 与磁盘一致则跳过
import hashlib, json, os, sys
from pathlib import Path

HERE = Path(__file__).parent
REAL = HERE / "real"
W, H = 1920, 1080

def sha256(p: Path) -> str:
    return hashlib.sha256(p.read_bytes()).hexdigest()

def main():
    REAL.mkdir(exist_ok=True)
    try:
        from PIL import Image
    except ImportError:
        print("❌ Pillow 未安装：pip install pillow"); sys.exit(1)
    manifest_path = REAL / "manifest.json"
    existing = json.loads(manifest_path.read_text()) if manifest_path.exists() else {}
    for fmt, ext, quality in [("PNG", "png", None), ("JPEG", "jpg", 92), ("TIFF", "tiff", None), ("WEBP", "webp", 90)]:
        out = REAL / f"gradient-{W}x{H}.{ext}"
        if out.exists() and existing.get(out.name, {}).get("sha256") == sha256(out):
            continue  # 幂等
        # 左上→右下渐变 + 中央纯色块（便于像素断言）
        img = Image.new("RGB", (W, H))
        px = img.load()
        for y in range(H):
            for x in range(W):
                v = int(255 * (x + y) / (W + H))
                px[x, y] = (v, v, v)
        # 中央 100x100 纯红块（R=255,G=0,B=0）
        for y in range(H//2 - 50, H//2 + 50):
            for x in range(W//2 - 50, W//2 + 50):
                px[x, y] = (255, 0, 0)
        img.save(out, format=fmt, quality=quality)
        existing[out.name] = {"width": W, "height": H, "format": fmt,
                              "bytes": out.stat().st_size, "sha256": sha256(out)}
    manifest_path.write_text(json.dumps(existing, indent=2))
    print(f"✅ fixtures ready: {len(existing)} files")

if __name__ == "__main__":
    main()
