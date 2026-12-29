/* Clicks a button again and again and measures how long the screen takes to show it.
   press <window id> <x> <y> <left> <top> <width> <height> <times>
   The last four numbers but one are the part of the window that changes with every click. */
#include <X11/Xlib.h>
#include <X11/Xutil.h>
#include <X11/extensions/XTest.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

static double now(void) {
  struct timespec t;
  clock_gettime(CLOCK_MONOTONIC, &t);
  return t.tv_sec * 1e3 + t.tv_nsec / 1e6;
}
static int up(const void *a, const void *b) { return *(double *)a > *(double *)b ? 1 : -1; }

int main(int c, char **v) {
  if (c != 9) return fprintf(stderr, "press window x y left top width height times\n"), 2;
  Display *d = XOpenDisplay(0);
  Window w = strtoul(v[1], 0, 0), child;
  int n = atoi(v[8]), rx, ry, late = 0;
  double *ms = malloc(n * sizeof *ms);
  XTranslateCoordinates(d, w, DefaultRootWindow(d), atoi(v[2]), atoi(v[3]), &rx, &ry, &child);
  XTestFakeMotionEvent(d, -1, rx, ry, 0);
  XSync(d, 0);
  usleep(200000);
  for (int i = 0; i < n; i++) {
#define LOOK() XGetImage(d, w, atoi(v[4]), atoi(v[5]), atoi(v[6]), atoi(v[7]), AllPlanes, ZPixmap)
    /* Down first: that alone may change the colour of the button. */
    XTestFakeButtonEvent(d, 1, 1, 0);
    XSync(d, 0);
    usleep(60000);
    XImage *a = LOOK();
    double t = now();
    XTestFakeButtonEvent(d, 1, 0, 0);
    XSync(d, 0);
    for (;;) {
      XImage *b = LOOK();
      int same = !memcmp(a->data, b->data, a->bytes_per_line * a->height);
      XDestroyImage(b);
      if (!same) break;
      if (now() - t > 3000) { late++; break; }
      usleep(200);
    }
    ms[i] = now() - t;
    XDestroyImage(a);
    usleep(30000);
  }
  qsort(ms, n, sizeof *ms, up);
  printf("%d clicks: median %.1f ms, p95 %.1f, p99 %.1f, longest %.1f, never shown %d\n", n, ms[n / 2], ms[n * 95 / 100], ms[n * 99 / 100], ms[n - 1], late);
  return late > 0;
}
