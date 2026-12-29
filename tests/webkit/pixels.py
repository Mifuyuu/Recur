"""Compares two pictures of the same size. usage: pixels.py web.png recur.ppm [out.png]
Says how many pixels differ by more than 3 and by more than 32 of 255 in any colour, and the mean."""
import sys
import numpy as np
from PIL import Image

a, b = (np.asarray(Image.open(p).convert("RGB")).astype(int) for p in sys.argv[1:3])
assert a.shape == b.shape, (a.shape, b.shape)
d = np.abs(a - b).max(axis=2)
print(f"{(d <= 3).mean() * 100:.2f}% of pixels within 3 of 255, {(d > 32).mean() * 100:.3f}% off by more than 32, mean difference {np.abs(a - b).mean():.3f}")
if len(sys.argv) > 3:
    Image.fromarray(np.concatenate([a, b, np.repeat(np.minimum(d * 4, 255)[:, :, None], 3, 2)], axis=1).astype("uint8")).save(sys.argv[3])
