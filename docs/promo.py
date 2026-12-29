"""Renders the short video for social posts, made for phones: tight framing, big captions right under the notch.

    cargo build --profile veloce --features banco
    python docs/promo.py out.mp4 [first second] [last second]        (needs numpy, pillow and ffmpeg)
"""
import os, subprocess, sys, threading
from concurrent.futures import ThreadPoolExecutor
from queue import Queue
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
import demo

FPS, W, H, CW, CH, CROP = 60, 1232, 960, 1232, 600, 16
LEAD, LENGTH = 2.5, 24.0  # the lead is played and thrown away
CAPTIONS = [
    (-1.0, 2.6, "A liquid glass notch", "for Windows 11"),
    (2.9, 4.7, "Lyrics in time", "Spotify, browsers and other players"),
    (5.2, 6.9, "Everything at a glance", "You choose what it shows"),
    (7.6, 9.7, "Your controls", "Volume, mic, night light and more"),
    (10.4, 11.9, "Your AI limits", "See how much is left"),
    (13.2, 16.3, "It glows when an agent", "is waiting for you"),
    (17.5, 19.5, "Notifications", "drop right out of it"),
    (19.9, 22.3, "LiquidNotch", "Free and open source, on GitHub"),
    (22.9, 99.0, "A liquid glass notch", "for Windows 11"),
]
demo.W, demo.H = W, H
demo.gx, demo.gy = np.meshgrid(np.linspace(0.08, 1.68, demo.LW, dtype=np.float32), np.linspace(0, 1, demo.LH, dtype=np.float32))


def caption(title, text):
    img = Image.new("RGBA", (W, 220), (0, 0, 0, 0))
    lines = [(74, title, demo.font(76, 700), 255), (154, text, demo.font(44, 550), 226)]
    d = ImageDraw.Draw(img)
    for y, s, f, _ in lines:
        d.text((W / 2, y), s, font=f, fill=(8, 6, 20, 190), anchor="mm")
    img = img.filter(ImageFilter.GaussianBlur(11))
    d = ImageDraw.Draw(img)
    for y, s, f, a in lines:
        t = Image.new("RGBA", img.size, (255, 255, 255, 0))
        ImageDraw.Draw(t).text((W / 2, y), s, font=f, fill=(255, 255, 255, a), anchor="mm")
        img = Image.alpha_composite(img, t)
    return demo.premul(img)


def main():
    out = sys.argv[1]
    first, last = (float(sys.argv[i]) if len(sys.argv) > i else v for i, v in ((2, 0.0), (3, LENGTH)))
    app = subprocess.Popen([demo.EXE, "--banco", os.path.join(os.path.dirname(os.path.abspath(out)), "-"), os.path.dirname(os.path.abspath(out))],
                           stdin=subprocess.PIPE, stdout=subprocess.PIPE, env={**os.environ, "FILM": "promo", "SCALA": "2"})
    enc = subprocess.Popen(["ffmpeg", "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "bgra", "-s", f"{W}x{H}", "-r", str(FPS), "-i", "-",
                            "-vf", f"crop={W - 2 * CROP}:{H}:{CROP}:0,scale=out_color_matrix=bt709:out_range=tv", "-pix_fmt", "yuv420p", "-colorspace", "bt709",
                            "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv", "-c:v", "libx264", "-preset", "medium", "-crf", "16",
                            "-g", "60", "-threads", "6", "-movflags", "+faststart", out], stdin=subprocess.PIPE)
    n = int((LEAD + last) * FPS)
    queue, ahead, pool = Queue(4), Queue(8), ThreadPoolExecutor(5)

    def schedule():
        for i in range(n):
            ahead.put(pool.submit(demo.wallpaper, 6 * np.sin(2 * np.pi * (i / FPS - LEAD) / LENGTH)))

    def backgrounds():
        for _ in range(n):
            b = ahead.get().result()
            queue.put(b)
            app.stdin.write(b[:CH].tobytes())
        app.stdin.close()

    for job in (schedule, backgrounds):
        threading.Thread(target=job, daemon=True).start()
    texts = [(a, b, caption(t, s)) for a, b, t, s in CAPTIONS]
    arrow, ax, ay = demo.pointer()
    for i in range(n):
        frame = queue.get()
        x, y, alpha, _, bottom = np.frombuffer(app.stdout.read(20), np.float32)
        notch = np.frombuffer(app.stdout.read(CW * CH * 4), np.uint8).reshape(CH, CW, 4)
        t = i / FPS - LEAD
        if t < first:
            continue
        demo.over(frame, notch, 0, 0)
        for a, b, img in texts:
            k = min((t - a) / 0.28, (b - t) / 0.22, 1)
            if k > 0:
                k = k * k * (3 - 2 * k)
                demo.over(frame, img, 0, int(round(bottom + 26 + 14 * (1 - k))), k)
        if alpha > 0.01:
            demo.over(frame, arrow, int(round(x - ax)), int(round(y - ay)), float(alpha))
        enc.stdin.write(frame.tobytes())
    enc.stdin.close()
    enc.wait()


main()
