"""Upcycle Deck demo animation, retro style (PNG frames for ffmpeg)."""
import math
import os
import sys

import cairocffi as cairo

W, H, FPS = 960, 540, 15
OUT = sys.argv[1] if len(sys.argv) > 1 else "frames"
os.makedirs(OUT, exist_ok=True)

# ------------------------------------------------------------------ palette
BG = "#ddb89b"
INK = "#2b2118"
QUIET = "#6e5a4a"
CREAM = "#f6ecdc"
PAPER = "#ecdcc6"          # screen background when on
TRACK = "#e1cfb7"
BODY = "#4a3b31"
OFF = "#231b15"
YELLOW = "#f2c14e"
TOMATO = "#e5603d"
PINK = "#ef9aa8"
GREEN = "#2e9e6a"
BLUE = "#3d7cc9"
PURPLE = "#8f74c8"
TEAL = "#2a9d8f"

DISPLAY, MONO, SANS = "Archivo Black", "DejaVu Sans Mono", "Inter"

PX, PY, PW, PH, PR = 100, 116, 760, 388, 44
SX, SY, SW, SH, SR = 142, 136, 676, 348, 14


def rgba(h, a=1.0):
    return (int(h[1:3], 16) / 255, int(h[3:5], 16) / 255, int(h[5:7], 16) / 255, a)


def ease(t):
    t = max(0.0, min(1.0, t))
    return t * t * (3 - 2 * t)


def seg(t, a, b):
    return max(0.0, min(1.0, (t - a) / (b - a)))


def rrect(c, x, y, w, h, r):
    r = min(r, w / 2, h / 2)
    c.new_sub_path()
    c.arc(x + w - r, y + r, r, -math.pi / 2, 0)
    c.arc(x + w - r, y + h - r, r, 0, math.pi / 2)
    c.arc(x + r, y + h - r, r, math.pi / 2, math.pi)
    c.arc(x + r, y + r, r, math.pi, 3 * math.pi / 2)
    c.close_path()


def font(c, face, size, bold=False):
    c.select_font_face(face, cairo.FONT_SLANT_NORMAL, cairo.FONT_WEIGHT_BOLD if bold else cairo.FONT_WEIGHT_NORMAL)
    c.set_font_size(size)


def width(c, s, face, size, bold=False):
    font(c, face, size, bold)
    return c.text_extents(s)[4]


def text(c, s, x, y, size, color=INK, face=SANS, bold=False, align="left", alpha=1.0):
    font(c, face, size, bold)
    adv = c.text_extents(s)[4]
    if align == "center":
        x -= adv / 2
    elif align == "right":
        x -= adv
    c.set_source_rgba(*rgba(color, alpha))
    c.move_to(x, y)
    c.show_text(s)
    return adv


def box(c, x, y, w, h, fill=CREAM, r=10, shadow=4, lw=2.5):
    if shadow:
        rrect(c, x + shadow, y + shadow, w, h, r)
        c.set_source_rgba(*rgba(INK))
        c.fill()
    rrect(c, x, y, w, h, r)
    c.set_source_rgba(*rgba(fill))
    c.fill_preserve()
    c.set_source_rgba(*rgba(INK))
    c.set_line_width(lw)
    c.stroke()


def window(c, x, y, w, h, title, bar, shadow=4, r=10):
    box(c, x, y, w, h, CREAM, r, shadow)
    c.save()
    rrect(c, x, y, w, h, r)
    c.clip()
    c.rectangle(x, y, w, 24)
    c.set_source_rgba(*rgba(bar))
    c.fill()
    c.restore()
    c.move_to(x, y + 24)
    c.line_to(x + w, y + 24)
    c.set_source_rgba(*rgba(INK))
    c.set_line_width(2.5)
    c.stroke()
    rrect(c, x, y, w, h, r)
    c.set_line_width(2.5)
    c.stroke()
    text(c, title, x + 10, y + 16.5, 11, INK, MONO, bold=True)
    # window controls
    bx = x + w - 14
    c.set_line_width(1.8)
    c.set_source_rgba(*rgba(INK))
    c.move_to(bx - 4, y + 8); c.line_to(bx + 4, y + 16); c.move_to(bx + 4, y + 8); c.line_to(bx - 4, y + 16); c.stroke()
    c.rectangle(bx - 22, y + 8, 8, 8); c.stroke()
    c.move_to(bx - 40, y + 16); c.line_to(bx - 32, y + 16); c.stroke()


def series(i, seed, base, amp):
    v = base + amp * (0.55 * math.sin(i * 0.19 + seed) + 0.3 * math.sin(i * 0.47 + seed * 2.1)
                      + 0.15 * math.sin(i * 1.13 + seed * 0.7))
    return max(2.0, min(98.0, v))


def chart(c, x, y, w, h, f, seed, base, amp, color, n=48, fill=True):
    # dotted grid
    c.set_source_rgba(*rgba(INK, 0.25))
    c.set_line_width(1)
    c.set_dash([2, 4])
    for k in (1, 2):
        c.move_to(x, y + h * k / 3); c.line_to(x + w, y + h * k / 3)
    c.stroke()
    c.set_dash([])
    pts = [(x + w * k / (n - 1), y + h - h * series(f - n + k, seed, base, amp) / 100) for k in range(n)]
    if fill:
        c.move_to(x, y + h)
        for p in pts:
            c.line_to(*p)
        c.line_to(x + w, y + h)
        c.close_path()
        c.set_source_rgba(*rgba(color, 0.35))
        c.fill()
    c.move_to(*pts[0])
    for p in pts[1:]:
        c.line_to(*p)
    c.set_source_rgba(*rgba(color if not fill else INK))
    c.set_line_width(2.2)
    c.set_line_join(cairo.LINE_JOIN_ROUND)
    c.stroke()


def meter(c, x, y, w, frac, color):
    rrect(c, x, y, w, 10, 3)
    c.set_source_rgba(*rgba(TRACK))
    c.fill()
    rrect(c, x, y, max(10, w * frac), 10, 3)
    c.set_source_rgba(*rgba(color))
    c.fill()
    rrect(c, x, y, w, 10, 3)
    c.set_source_rgba(*rgba(INK))
    c.set_line_width(1.8)
    c.stroke()


def tag(c, s, x_right, y, fill=CREAM):
    w = width(c, s, MONO, 11, True) + 16
    box(c, x_right - w, y, w, 22, fill, 6, 2, 1.8)
    text(c, s, x_right - w + 8, y + 15, 11, INK, MONO, True)


def logo(c, cx, cy, r, color, rot=0.0):
    lw = r * 0.26
    for pass_, (col, extra) in enumerate([(INK, 4.5), (color, 0)]):
        c.set_line_width(lw + extra)
        c.set_line_cap(cairo.LINE_CAP_ROUND)
        c.set_source_rgba(*rgba(col))
        for k in range(2):
            a0 = rot + k * math.pi + 0.35
            a1 = a0 + math.pi - 0.7
            c.new_path()
            c.arc(cx, cy, r, a0, a1)
            c.stroke()
            ex, ey = cx + r * math.cos(a1), cy + r * math.sin(a1)
            tx, ty = -math.sin(a1), math.cos(a1)
            nx, ny = math.cos(a1), math.sin(a1)
            s = lw * 1.5 + extra * 0.6
            c.new_path()
            c.move_to(ex + tx * s * 1.15, ey + ty * s * 1.15)
            c.line_to(ex + nx * s, ey + ny * s)
            c.line_to(ex - nx * s, ey - ny * s)
            c.close_path()
            c.fill()


# ------------------------------------------------------------------ pages
def page_system(c, ox, f):
    m, gap = 14, 16
    cw = (SW - 2 * m - gap - 4) / 2
    ch = (SH - 2 * m - 22 - gap - 4) / 2
    x0, y0 = SX + ox + m, SY + m
    # processor
    x, y = x0, y0
    window(c, x, y, cw, ch, "cpu.sys", TEAL)
    cpu = series(f, 0.3, 42, 22)
    adv = text(c, f"{cpu:.0f}", x + 14, y + 62, 30, INK, DISPLAY)
    text(c, "%", x + 18 + adv, y + 62, 15, QUIET, MONO, True)
    tag(c, f"{52 + cpu / 10:.0f}°C", x + cw - 12, y + 36)
    chart(c, x + 12, y + 72, cw - 24, ch - 82, f, 0.3, 42, 22, TEAL)
    # graphics
    x = x0 + cw + gap
    window(c, x, y, cw, ch, "gpu.sys", GREEN)
    gpu = series(f, 2.2, 38, 26)
    adv = text(c, f"{gpu:.0f}", x + 14, y + 62, 30, INK, DISPLAY)
    text(c, "%", x + 18 + adv, y + 62, 15, QUIET, MONO, True)
    tag(c, f"{55 + gpu / 8:.0f}°C · {60 + gpu * 1.9:.0f} W", x + cw - 12, y + 36)
    chart(c, x + 12, y + 72, cw - 24, ch - 82, f, 2.2, 38, 26, GREEN)
    # memory
    x, y = x0, y0 + ch + gap
    window(c, x, y, cw, ch, "memory", PURPLE)
    text(c, "up 3d 5h", x + cw - 62, y + 16.5, 11, INK, MONO, True, align="right")
    ram = 20.5 + 2.5 * math.sin(f * 0.08)
    text(c, "RAM", x + 14, y + 44, 12, QUIET, MONO, True)
    text(c, f"{ram:.1f}/32 GB", x + cw - 14, y + 44, 12, INK, MONO, True, align="right")
    meter(c, x + 14, y + 50, cw - 28, ram / 32, PURPLE)
    vram = 5.2 + 1.2 * math.sin(f * 0.11 + 1)
    text(c, "VRAM", x + 14, y + 78, 12, QUIET, MONO, True)
    text(c, f"{vram:.1f}/12 GB", x + cw - 14, y + 78, 12, INK, MONO, True, align="right")
    meter(c, x + 14, y + 84, cw - 28, vram / 12, GREEN)
    dw = (cw - 28 - 2 * 12) / 3
    for k, (name, v) in enumerate([("C:", 0.61), ("D:", 0.73), ("E:", 0.08)]):
        dx = x + 14 + k * (dw + 12)
        text(c, name, dx, y + 112, 11, QUIET, MONO, True)
        text(c, f"{v * 100:.0f}%", dx + dw, y + 112, 11, INK, MONO, True, align="right")
        meter(c, dx, y + 117, dw, v, YELLOW)
    # network
    x = x0 + cw + gap
    window(c, x, y, cw, ch, "network", YELLOW)
    text(c, "ping 12ms", x + cw - 62, y + 16.5, 11, INK, MONO, True, align="right")
    down = series(f, 4.0, 45, 40)
    text(c, f"↓ {down / 8:.1f} MB/s", x + 14, y + 50, 15, TOMATO, MONO, True)
    text(c, f"↑ {120 + down * 2:.0f} KB/s", x + 158, y + 50, 15, BLUE, MONO, True)
    chart(c, x + 12, y + 60, cw - 24, ch - 70, f, 4.0, 45, 40, TOMATO)
    chart(c, x + 12, y + 60, cw - 24, ch - 70, f, 1.5, 10, 6, BLUE, fill=False)


DECK = [("folder", "Files", YELLOW), ("globe", "Browser", BLUE), ("term", "Terminal", GREEN),
        ("tasks", "Task Mgr", TEAL), ("play", "Play/Pause", PINK), ("next", "Next", PINK),
        ("vol", "Volume", PURPLE), ("mute", "Mic", TOMATO)]


def icon(c, kind, cx, cy):
    c.set_source_rgba(*rgba(INK))
    c.set_line_width(2.6)
    c.set_line_cap(cairo.LINE_CAP_ROUND)
    c.set_line_join(cairo.LINE_JOIN_ROUND)
    c.new_path()
    if kind == "folder":
        c.move_to(cx - 14, cy - 8); c.line_to(cx - 5, cy - 8); c.line_to(cx - 2, cy - 4)
        c.line_to(cx + 14, cy - 4); c.line_to(cx + 14, cy + 10); c.line_to(cx - 14, cy + 10); c.close_path()
        c.set_source_rgba(*rgba(CREAM)); c.fill_preserve(); c.set_source_rgba(*rgba(INK)); c.stroke()
    elif kind == "globe":
        c.arc(cx, cy, 13, 0, 2 * math.pi); c.set_source_rgba(*rgba(CREAM)); c.fill_preserve()
        c.set_source_rgba(*rgba(INK)); c.stroke()
        c.save(); c.translate(cx, cy); c.scale(0.45, 1); c.arc(0, 0, 13, 0, 2 * math.pi); c.restore(); c.stroke()
        c.move_to(cx - 13, cy); c.line_to(cx + 13, cy); c.stroke()
    elif kind == "term":
        rrect(c, cx - 15, cy - 11, 30, 22, 4); c.set_source_rgba(*rgba(INK)); c.fill()
        c.set_source_rgba(*rgba(CREAM))
        c.move_to(cx - 8, cy - 4); c.line_to(cx - 3, cy); c.line_to(cx - 8, cy + 4); c.stroke()
        c.move_to(cx, cy + 5); c.line_to(cx + 8, cy + 5); c.stroke()
    elif kind == "tasks":
        for k, hh in enumerate([9, 20, 14]):
            c.rectangle(cx - 12 + k * 9, cy + 10 - hh, 6, hh); c.fill()
    elif kind == "play":
        c.move_to(cx - 10, cy - 11); c.line_to(cx + 1, cy); c.line_to(cx - 10, cy + 11); c.close_path(); c.fill()
        c.rectangle(cx + 4, cy - 10, 3.5, 20); c.fill(); c.rectangle(cx + 10, cy - 10, 3.5, 20); c.fill()
    elif kind == "next":
        c.move_to(cx - 11, cy - 10); c.line_to(cx + 3, cy); c.line_to(cx - 11, cy + 10); c.close_path(); c.fill()
        c.rectangle(cx + 5, cy - 10, 4, 20); c.fill()
    elif kind == "vol":
        c.move_to(cx - 13, cy - 5); c.line_to(cx - 7, cy - 5); c.line_to(cx, cy - 11); c.line_to(cx, cy + 11)
        c.line_to(cx - 7, cy + 5); c.line_to(cx - 13, cy + 5); c.close_path(); c.fill()
        c.new_path(); c.arc(cx + 2, cy, 7, -0.9, 0.9); c.stroke()
        c.new_path(); c.arc(cx + 2, cy, 13, -0.9, 0.9); c.stroke()
    elif kind == "mute":
        rrect(c, cx - 5, cy - 13, 10, 16, 5); c.fill()
        c.new_path(); c.arc(cx, cy - 2, 9, 0.2, math.pi - 0.2); c.stroke()
        c.move_to(cx, cy + 7); c.line_to(cx, cy + 12); c.stroke()


def page_deck(c, ox, f, tap_t=None):
    m, gap = 14, 16
    bw = (SW - 2 * m - 3 * gap - 4) / 4
    bh = (SH - 2 * m - 22 - gap - 4) / 2
    for i, (kind, label, col) in enumerate(DECK):
        cx_, rw = i % 4, i // 4
        x = SX + ox + m + cx_ * (bw + gap)
        y = SY + m + rw * (bh + gap)
        pressed = tap_t is not None and i == 1 and 0.15 <= tap_t <= 0.75
        lit = tap_t is not None and i == 1 and 0.15 <= tap_t <= 1.8
        d = 3 if pressed else 0
        box(c, x + d, y + d, bw, bh, "#fff6e3" if lit else CREAM, 12, 1 if pressed else 4)
        tx, ty = x + d + bw / 2, y + d + bh / 2 - 14
        box(c, tx - 26, ty - 24, 52, 48, col, 10, 0, 2.2)
        icon(c, kind, tx, ty)
        text(c, label, tx, y + d + bh - 18, 13, INK, MONO, True, align="center")
    if tap_t is not None and 0 <= tap_t <= 2.2:
        bx = SX + ox + m + 1 * (bw + gap) + bw / 2 + 14
        by = SY + m + bh / 2 + 18
        a = 1 - seg(tap_t, 0.6, 1.0)
        if a > 0:   # pixel-ish cursor hand: simple arrow
            c.save()
            c.translate(bx, by - 8 * (1 - ease(seg(tap_t, 0, 0.15))))
            c.move_to(0, 0); c.line_to(0, 24); c.line_to(6, 18); c.line_to(11, 28); c.line_to(15, 26)
            c.line_to(10, 16); c.line_to(18, 16); c.close_path()
            c.set_source_rgba(*rgba(CREAM, a)); c.fill_preserve()
            c.set_source_rgba(*rgba(INK, a)); c.set_line_width(2); c.stroke()
            c.restore()
        ta = ease(seg(tap_t, 0.6, 0.85)) * (1 - ease(seg(tap_t, 1.9, 2.2)))
        if ta > 0:
            msg = "Opening the browser on your PC..."
            w = width(c, msg, MONO, 13, True) + 48
            tx, ty = SX + ox + SW / 2 - w / 2, SY + SH - 80 + 8 * (1 - ta)
            c.push_group()
            box(c, tx, ty, w, 36, CREAM, 8, 3, 2.2)
            c.rectangle(tx + 14, ty + 12, 12, 12)
            c.set_source_rgba(*rgba(GREEN)); c.fill_preserve()
            c.set_source_rgba(*rgba(INK)); c.set_line_width(1.8); c.stroke()
            text(c, msg, tx + 34, ty + 23, 13, INK, MONO, True)
            c.pop_group_to_source()
            c.paint_with_alpha(ta)


TASKS = ["Review the agent PR", "Buy a phone stand", "Learn Rust traits", "Test QR pairing"]


def page_focus(c, ox, f, lt):
    m, gap = 14, 16
    lw_ = 246
    x, y, h = SX + ox + m, SY + m, SH - 2 * m - 22 - 4
    window(c, x, y, lw_, h, "pomodoro.exe", TOMATO)
    text(c, "3/4", x + lw_ - 62, y + 16.5, 11, INK, MONO, True, align="right")
    cx, cy, r = x + lw_ / 2, y + h / 2 + 14, 86
    left = 25 * 60 - 7 * 60 - 12 - int(lt * 19)
    frac = left / (25 * 60)
    c.set_line_width(18)
    c.new_path(); c.arc(cx, cy, r, 0, 2 * math.pi)
    c.set_source_rgba(*rgba(TRACK)); c.stroke()
    c.set_line_cap(cairo.LINE_CAP_BUTT)
    c.new_path(); c.arc(cx, cy, r, -math.pi / 2, -math.pi / 2 + 2 * math.pi * frac)
    c.set_source_rgba(*rgba(TOMATO)); c.stroke()
    c.set_source_rgba(*rgba(INK)); c.set_line_width(2.2)
    c.new_path(); c.arc(cx, cy, r + 9, 0, 2 * math.pi); c.stroke()
    c.new_path(); c.arc(cx, cy, r - 9, 0, 2 * math.pi); c.stroke()
    text(c, f"{left // 60:02d}:{left % 60:02d}", cx, cy + 10, 30, INK, DISPLAY, align="center")
    text(c, "FOCUS", cx, cy + 32, 12, QUIET, MONO, True, align="center")
    # tasks
    rx = x + lw_ + gap
    rw = SW - 2 * m - lw_ - gap - 4
    th = 176
    window(c, rx, y, rw, th, "tasks.txt", GREEN)
    done_n = sum(1 for k in range(2) if lt > 0.8 + k * 0.9)
    text(c, f"{done_n}/{len(TASKS)} done", rx + rw - 62, y + 16.5, 11, INK, MONO, True, align="right")
    for k, t in enumerate(TASKS):
        ty = y + 52 + k * 32
        done = k < 2 and lt > 0.8 + k * 0.9
        c.rectangle(rx + 14, ty - 13, 17, 17)
        c.set_source_rgba(*rgba(GREEN if done else CREAM)); c.fill_preserve()
        c.set_source_rgba(*rgba(INK)); c.set_line_width(2.2); c.stroke()
        if done:
            c.set_line_width(2.6)
            c.move_to(rx + 18, ty - 5); c.line_to(rx + 22, ty - 1); c.line_to(rx + 28, ty - 9); c.stroke()
        adv = text(c, t, rx + 42, ty + 1, 15, QUIET if done else INK)
        if done:
            c.set_source_rgba(*rgba(QUIET)); c.set_line_width(1.8)
            c.move_to(rx + 42, ty - 4); c.line_to(rx + 42 + adv, ty - 4); c.stroke()
    # calendar
    ay = y + th + gap
    ah = h - th - gap
    window(c, ay * 0 + rx, ay, rw, ah, "calendar", BLUE)
    text(c, "today", rx + rw - 62, ay + 16.5, 11, INK, MONO, True, align="right")
    c.rectangle(rx + 14, ay + 36, 6, 34)
    c.set_source_rgba(*rgba(PINK)); c.fill_preserve()
    c.set_source_rgba(*rgba(INK)); c.set_line_width(1.8); c.stroke()
    text(c, "14:00", rx + 30, ay + 51, 14, INK, MONO, True)
    text(c, "Sprint review", rx + 86, ay + 51, 15, INK, SANS, True)
    text(c, "in 25 min · up next", rx + 30, ay + 68, 11, TOMATO, MONO, True)
    text(c, "16:30", rx + 30, ay + 92, 14, QUIET, MONO, True)
    text(c, "Dentist", rx + 86, ay + 92, 15, QUIET)


def dots(c, active):
    cx, y = SX + SW / 2, SY + SH - 16
    for k in range(3):
        on = 1 - min(1, abs(active - k))
        w = 10 + 14 * on
        x = cx + (k - 1) * 22 - w / 2
        c.rectangle(x, y - 4, w, 8)
        c.set_source_rgba(*rgba(TOMATO if on > 0.5 else CREAM)); c.fill_preserve()
        c.set_source_rgba(*rgba(INK)); c.set_line_width(1.8); c.stroke()


# ------------------------------------------------------------------ phone and scene
def phone_body(c, on):
    rrect(c, PX + 10, PY + 10, PW, PH, PR)
    c.set_source_rgba(*rgba(INK)); c.fill()
    rrect(c, PX, PY, PW, PH, PR)
    c.set_source_rgba(*rgba(BODY)); c.fill_preserve()
    c.set_source_rgba(*rgba(INK)); c.set_line_width(3); c.stroke()
    c.arc(PX + 21, PY + PH / 2, 5, 0, 2 * math.pi)
    c.set_source_rgba(*rgba(OFF)); c.fill()
    rrect(c, SX, SY, SW, SH, SR)
    c.set_source_rgba(*rgba(OFF)); c.fill()


def screen_outline(c):
    rrect(c, SX, SY, SW, SH, SR)
    c.set_source_rgba(*rgba(INK)); c.set_line_width(3); c.stroke()


def scale_about(c, s, cx=W / 2, cy=PY + PH / 2):
    c.translate(cx, cy); c.scale(s, s); c.translate(-cx, -cy)


def crosshairs(c):
    c.set_source_rgba(*rgba(INK, 0.45)); c.set_line_width(1.2)
    for (x, y) in [(70, 64), (890, 476)]:
        c.move_to(x - 40, y); c.line_to(x + 40, y); c.move_to(x, y - 40); c.line_to(x, y + 40)
    c.stroke()
    for (x, y) in [(900, 60), (60, 480)]:
        c.rectangle(x - 4, y - 4, 8, 8)
    c.stroke()


def caption(c, title, sub, a):
    if a <= 0:
        return
    text(c, title, W / 2, 56, 25, INK, DISPLAY, align="center", alpha=a)
    if sub:
        text(c, sub, W / 2, 84, 15, QUIET, MONO, True, align="center", alpha=a)


CAPS = [
    (0.0, 2.3, "That old phone in a drawer...", ""),
    (2.3, 3.8, "...gets a second life.", ""),
    (3.8, 7.7, "It becomes your PC's dashboard", "live CPU, GPU, memory and network"),
    (7.7, 11.1, "A shortcut deck", "one tap opens apps, sites and commands"),
    (11.1, 14.6, "And your focus corner", "pomodoro, tasks and calendar"),
]

TOTAL = 17.4
N = int(TOTAL * FPS)

for i in range(N):
    t = i / FPS
    surf = cairo.ImageSurface(cairo.FORMAT_ARGB32, W, H)
    c = cairo.Context(surf)
    c.set_source_rgba(*rgba(BG)); c.paint()
    crosshairs(c)

    for a0, a1, ti, su in CAPS:
        if a0 - 0.01 <= t <= a1 + 0.01:
            caption(c, ti, su, ease(seg(t, a0, a0 + 0.35)) * (1 - ease(seg(t, a1 - 0.3, a1))))

    end = ease(seg(t, 14.6, 15.3))
    if end < 1:
        c.push_group()
        c.save()
        scale_about(c, 1 - 0.2 * end)
        phone_body(c, t >= 2.4)
        c.save()
        rrect(c, SX, SY, SW, SH, SR); c.clip()
        if t < 2.4:
            g = cairo.LinearGradient(SX, SY, SX + SW, SY + SH)
            g.add_color_stop_rgba(0.0, 1, 1, 1, 0.0)
            g.add_color_stop_rgba(0.45, 1, 1, 1, 0.06)
            g.add_color_stop_rgba(0.55, 1, 1, 1, 0.0)
            c.set_source(g); c.paint()
            bx, by = SX + SW / 2 - 26, SY + SH / 2 - 14
            on = math.sin(t * 5) > 0
            rrect(c, bx, by, 48, 28, 4)
            c.set_source_rgba(*rgba(TOMATO, 0.9 if on else 0.35)); c.set_line_width(3); c.stroke()
            c.rectangle(bx + 50, by + 9, 5, 10); c.fill()
            c.rectangle(bx + 6, by + 6, 7, 16); c.fill()
        else:
            on_a = ease(seg(t, 2.4, 2.7))
            c.set_source_rgba(*rgba(PAPER, on_a)); c.paint()
            if t < 3.8:
                la = ease(seg(t, 2.5, 2.8)) * (1 - ease(seg(t, 3.45, 3.8)))
                c.push_group()
                wx, wy, ww, wh = SX + SW / 2 - 160, SY + SH / 2 - 92, 320, 176
                window(c, wx, wy, ww, wh, "upcycle-deck", YELLOW)
                logo(c, wx + ww / 2, wy + 74, 26, GREEN, rot=t * 2.5)
                prog = ease(seg(t, 2.6, 3.4))
                text(c, "starting..." if prog < 1 else "ready!", wx + 20, wy + 134, 12, INK, MONO, True)
                c.rectangle(wx + 20, wy + 142, ww - 40, 16)
                c.set_source_rgba(*rgba(TRACK)); c.fill_preserve()
                c.set_source_rgba(*rgba(INK)); c.set_line_width(2); c.stroke()
                for k in range(int(prog * 14)):
                    c.rectangle(wx + 24 + k * ((ww - 48) / 14), wy + 146, (ww - 48) / 14 - 3, 8)
                c.set_source_rgba(*rgba(GREEN)); c.fill()
                c.pop_group_to_source()
                c.paint_with_alpha(la)
                pa2 = ease(seg(t, 3.45, 3.8))
                if pa2 > 0:
                    c.push_group()
                    page_system(c, 0, i); dots(c, 0)
                    c.pop_group_to_source()
                    c.paint_with_alpha(pa2)
            else:
                p = ease(seg(t, 7.7, 8.2)) + ease(seg(t, 11.1, 11.6))
                ox = -p * SW
                if p < 1:
                    page_system(c, ox, i)
                if 0 < p < 2:
                    page_deck(c, ox + SW, i, t - 8.9 if t >= 8.9 else None)
                if p > 1:
                    page_focus(c, ox + 2 * SW, i, t - 11.6)
                dots(c, p)
        c.restore()
        screen_outline(c)
        c.restore()
        c.pop_group_to_source()
        c.paint_with_alpha(1 - end)

    if end > 0:
        k = ease(seg(t, 14.9, 15.5))
        c.push_group()
        c.save()
        scale_about(c, 0.9 + 0.1 * k, W / 2, 300)
        wx, wy, ww, wh = 150, 128, 660, 330
        window(c, wx, wy, ww, wh, "upcycle-deck.exe", YELLOW, shadow=8, r=12)
        logo(c, W / 2, wy + 86, 34, GREEN, rot=-0.4 + (t - 14.6) * 0.5)
        w1 = width(c, "Upcycle ", DISPLAY, 50)
        w2 = width(c, "Deck", DISPLAY, 50)
        x = W / 2 - (w1 + w2) / 2
        text(c, "Upcycle ", x, wy + 186, 50, GREEN, DISPLAY)
        text(c, "Deck", x + w1, wy + 186, 50, INK, DISPLAY)
        text(c, "Give your old phone a second life:", W / 2, wy + 222, 17, INK, SANS, True, align="center")
        text(c, "a desk panel and a shortcut deck for your PC.", W / 2, wy + 246, 17, INK, align="center")
        chips = [("Android", PINK), ("Windows & Linux", BLUE), ("No login", YELLOW), ("Open source", GREEN)]
        ws = [width(c, s, MONO, 12, True) + 24 for s, _ in chips]
        x = W / 2 - (sum(ws) + 14 * (len(ws) - 1)) / 2
        for (s, col), w in zip(chips, ws):
            box(c, x, wy + 270, w, 30, col, 8, 3, 2.2)
            text(c, s, x + 12, wy + 290, 12, INK, MONO, True)
            x += w + 14
        c.restore()
        c.pop_group_to_source()
        c.paint_with_alpha(k)

    surf.write_to_png(os.path.join(OUT, f"f{i:04d}.png"))

print(N, "frames")
