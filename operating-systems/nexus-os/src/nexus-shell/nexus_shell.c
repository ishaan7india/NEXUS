/*
 * nexus-shell — Original lightweight framebuffer mobile shell for NEXUS OS 0.3.0 (Atlas).
 *
 * Targets Linux /dev/fb0 (VirtIO-GPU KMS fbdev emulation) with zero external dependencies.
 * Features:
 * - Auto-detects resolution & stride via FBIOGET_VSCREENINFO / FBIOGET_FSCREENINFO.
 * - Live status bar reading /proc/meminfo, /proc/uptime, /etc/hostname, /var/lib/nexus/boot-count.
 * - 6 interactive app tiles: System Info, Health, Services, Packages, Storage, Terminal.
 * - Keyboard navigation via /dev/input/event* (virtio-keyboard): Arrows, Enter, Esc/q.
 * - Supports `--dump-ppm <path>` for deterministic headless screenshot verification.
 */

#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <linux/fb.h>
#include <linux/input.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <sys/select.h>
#include <time.h>
#include <unistd.h>

/* Compact 5x7 ASCII glyph subset + fallback (covers 0x20..0x7E cleanly in 5 bytes/char). */
static const uint8_t FONT5X7[][5] = {
    {0x00,0x00,0x00,0x00,0x00}, /*   */ {0x00,0x00,0x5F,0x00,0x00}, /* ! */
    {0x00,0x07,0x00,0x07,0x00}, /* " */ {0x14,0x7F,0x14,0x7F,0x14}, /* # */
    {0x24,0x2A,0x7F,0x2A,0x12}, /* $ */ {0x23,0x13,0x08,0x64,0x62}, /* % */
    {0x36,0x49,0x55,0x22,0x50}, /* & */ {0x00,0x05,0x03,0x00,0x00}, /* ' */
    {0x00,0x1C,0x22,0x41,0x00}, /* ( */ {0x00,0x41,0x22,0x1C,0x00}, /* ) */
    {0x08,0x2A,0x1C,0x2A,0x08}, /* * */ {0x08,0x08,0x3E,0x08,0x08}, /* + */
    {0x00,0x50,0x30,0x00,0x00}, /* , */ {0x08,0x08,0x08,0x08,0x08}, /* - */
    {0x00,0x60,0x60,0x00,0x00}, /* . */ {0x20,0x10,0x08,0x04,0x02}, /* / */
    {0x3E,0x51,0x49,0x45,0x3E}, /* 0 */ {0x00,0x42,0x7F,0x40,0x00}, /* 1 */
    {0x42,0x61,0x51,0x49,0x46}, /* 2 */ {0x21,0x41,0x45,0x4B,0x31}, /* 3 */
    {0x18,0x14,0x12,0x7F,0x10}, /* 4 */ {0x27,0x45,0x45,0x45,0x39}, /* 5 */
    {0x3C,0x4A,0x49,0x49,0x30}, /* 6 */ {0x01,0x71,0x09,0x05,0x03}, /* 7 */
    {0x36,0x49,0x49,0x49,0x36}, /* 8 */ {0x06,0x49,0x49,0x29,0x1E}, /* 9 */
    {0x00,0x36,0x36,0x00,0x00}, /* : */ {0x00,0x56,0x36,0x00,0x00}, /* ; */
    {0x00,0x08,0x14,0x22,0x41}, /* < */ {0x14,0x14,0x14,0x14,0x14}, /* = */
    {0x41,0x22,0x14,0x08,0x00}, /* > */ {0x02,0x01,0x51,0x09,0x06}, /* ? */
    {0x32,0x49,0x79,0x41,0x3E}, /* @ */ {0x7E,0x11,0x11,0x11,0x7E}, /* A */
    {0x7F,0x49,0x49,0x49,0x36}, /* B */ {0x3E,0x41,0x41,0x41,0x22}, /* C */
    {0x7F,0x41,0x41,0x22,0x1C}, /* D */ {0x7F,0x49,0x49,0x49,0x41}, /* E */
    {0x7F,0x09,0x09,0x09,0x01}, /* F */ {0x3E,0x41,0x41,0x51,0x72}, /* G */
    {0x7F,0x08,0x08,0x08,0x7F}, /* H */ {0x00,0x41,0x7F,0x41,0x00}, /* I */
    {0x20,0x40,0x41,0x3F,0x01}, /* J */ {0x7F,0x08,0x14,0x22,0x41}, /* K */
    {0x7F,0x40,0x40,0x40,0x40}, /* L */ {0x7F,0x02,0x0C,0x02,0x7F}, /* M */
    {0x7F,0x04,0x08,0x10,0x7F}, /* N */ {0x3E,0x41,0x41,0x41,0x3E}, /* O */
    {0x7F,0x09,0x09,0x09,0x06}, /* P */ {0x3E,0x41,0x51,0x21,0x5E}, /* Q */
    {0x7F,0x09,0x19,0x29,0x46}, /* R */ {0x46,0x49,0x49,0x49,0x31}, /* S */
    {0x01,0x01,0x7F,0x01,0x01}, /* T */ {0x3F,0x40,0x40,0x40,0x3F}, /* U */
    {0x1F,0x20,0x40,0x20,0x1F}, /* V */ {0x7F,0x20,0x18,0x20,0x7F}, /* W */
    {0x63,0x14,0x08,0x14,0x63}, /* X */ {0x03,0x04,0x78,0x04,0x03}, /* Y */
    {0x61,0x51,0x49,0x45,0x43}, /* Z */ {0x00,0x7F,0x41,0x41,0x00}, /* [ */
    {0x02,0x04,0x08,0x10,0x20}, /* \ */ {0x00,0x41,0x41,0x7F,0x00}, /* ] */
    {0x04,0x02,0x01,0x02,0x04}, /* ^ */ {0x40,0x40,0x40,0x40,0x40}, /* _ */
    {0x00,0x01,0x02,0x04,0x00}, /* ` */ {0x20,0x54,0x54,0x54,0x78}, /* a */
    {0x7F,0x48,0x44,0x44,0x38}, /* b */ {0x38,0x44,0x44,0x44,0x20}, /* c */
    {0x38,0x44,0x44,0x48,0x7F}, /* d */ {0x38,0x54,0x54,0x54,0x18}, /* e */
    {0x08,0x7E,0x09,0x01,0x02}, /* f */ {0x0C,0x52,0x52,0x52,0x3E}, /* g */
    {0x7F,0x08,0x04,0x04,0x78}, /* h */ {0x00,0x44,0x7D,0x40,0x00}, /* i */
    {0x20,0x40,0x44,0x3D,0x00}, /* j */ {0x7F,0x10,0x28,0x44,0x00}, /* k */
    {0x00,0x41,0x7F,0x40,0x00}, /* l */ {0x7C,0x04,0x18,0x04,0x78}, /* m */
    {0x7C,0x08,0x04,0x04,0x78}, /* n */ {0x38,0x44,0x44,0x44,0x38}, /* o */
    {0x7C,0x14,0x14,0x14,0x08}, /* p */ {0x08,0x14,0x14,0x18,0x7C}, /* q */
    {0x7C,0x08,0x04,0x04,0x08}, /* r */ {0x48,0x54,0x54,0x54,0x20}, /* s */
    {0x04,0x3F,0x44,0x40,0x20}, /* t */ {0x3C,0x40,0x40,0x20,0x7C}, /* u */
    {0x1C,0x20,0x40,0x20,0x1C}, /* v */ {0x3C,0x40,0x30,0x40,0x3C}, /* w */
    {0x44,0x28,0x10,0x28,0x44}, /* x */ {0x0C,0x50,0x50,0x50,0x3C}, /* y */
    {0x44,0x64,0x54,0x4C,0x44}, /* z */ {0x00,0x08,0x36,0x41,0x00}, /* { */
    {0x00,0x00,0x7F,0x00,0x00}, /* | */ {0x00,0x41,0x36,0x08,0x00}, /* } */
    {0x08,0x04,0x08,0x10,0x08}, /* ~ */
};

typedef struct {
    int width;
    int height;
    uint32_t *pixels;
} Canvas;

static void fill_rect(Canvas *c, int x, int y, int w, int h, uint32_t color) {
    if (x < 0) { w += x; x = 0; }
    if (y < 0) { h += y; y = 0; }
    if (x + w > c->width) w = c->width - x;
    if (y + h > c->height) h = c->height - y;
    for (int py = y; py < y + h; py++) {
        uint32_t *row = c->pixels + py * c->width;
        for (int px = x; px < x + w; px++) row[px] = color;
    }
}

static void draw_border(Canvas *c, int x, int y, int w, int h, int t, uint32_t color) {
    fill_rect(c, x, y, w, t, color);
    fill_rect(c, x, y + h - t, w, t, color);
    fill_rect(c, x, y, t, h, color);
    fill_rect(c, x + w - t, y, t, h, color);
}

static void draw_char(Canvas *c, int x, int y, char ch, int scale, uint32_t color) {
    if (ch < 0x20 || ch > 0x7E) ch = '?';
    const uint8_t *g = FONT5X7[ch - 0x20];
    for (int col = 0; col < 5; col++) {
        uint8_t bits = g[col];
        for (int row = 0; row < 7; row++) {
            if (bits & (1u << row)) {
                fill_rect(c, x + col * scale, y + row * scale, scale, scale, color);
            }
        }
    }
}

static void draw_text(Canvas *c, int x, int y, const char *s, int scale, uint32_t color) {
    int cx = x;
    for (; *s; s++) {
        if (*s == '\n') { y += 10 * scale; cx = x; continue; }
        draw_char(c, cx, y, *s, scale, color);
        cx += 6 * scale;
    }
}

static void read_first_line(const char *path, char *buf, size_t n) {
    buf[0] = '\0';
    FILE *f = fopen(path, "r");
    if (!f) { snprintf(buf, n, "n/a"); return; }
    if (!fgets(buf, (int)n, f)) buf[0] = '\0';
    fclose(f);
    size_t len = strlen(buf);
    while (len > 0 && (buf[len - 1] == '\n' || buf[len - 1] == '\r')) buf[--len] = '\0';
}

static void read_mem_summary(char *buf, size_t n) {
    long total = 0, avail = 0;
    FILE *f = fopen("/proc/meminfo", "r");
    if (f) {
        char line[128];
        while (fgets(line, sizeof(line), f)) {
            if (sscanf(line, "MemTotal: %ld kB", &total) == 1) continue;
            if (sscanf(line, "MemAvailable: %ld kB", &avail) == 1) continue;
        }
        fclose(f);
    }
    if (total > 0) snprintf(buf, n, "%ld/%ld MB FREE", avail / 1024, total / 1024);
    else snprintf(buf, n, "MEM N/A");
}

static void run_cmd_capture(const char *cmd, char *out, size_t n) {
    out[0] = '\0';
    FILE *p = popen(cmd, "r");
    if (!p) { snprintf(out, n, "failed to run: %s", cmd); return; }
    size_t got = fread(out, 1, n - 1, p);
    out[got] = '\0';
    pclose(p);
}

static const char *APP_TITLES[6] = {
    "SYSTEM INFO", "HEALTH", "SERVICES", "PACKAGES", "STORAGE", "EXIT"
};
static const char *APP_SUBS[6] = {
    "nexus-info", "nexus-health", "nexus-svc", "nexus-pkg", "df -h /", "return tty"
};
static const uint32_t APP_ACCENTS[6] = {
    0x6EE7D2, 0x34D399, 0x60A5FA, 0xA78BFA, 0xFBBF24, 0xFB7185
};

static void render_ui(Canvas *c, int selected, int active_app, const char *app_output) {
    const uint32_t BG = 0x090C11;
    const uint32_t SURFACE = 0x111722;
    const uint32_t CARD = 0x161E2C;
    const uint32_t BORDER = 0x263142;
    const uint32_t TEAL = 0x6EE7D2;
    const uint32_t FG = 0xF1F5F9;
    const uint32_t MUTED = 0x94A3B8;

    fill_rect(c, 0, 0, c->width, c->height, BG);

    /* Top status bar */
    fill_rect(c, 0, 0, c->width, 40, SURFACE);
    fill_rect(c, 0, 39, c->width, 1, BORDER);

    char clock_buf[32], mem_buf[48], boot_buf[24], host_buf[48], status_right[160];
    time_t now = time(NULL);
    struct tm *tm_info = gmtime(&now);
    if (tm_info) strftime(clock_buf, sizeof(clock_buf), "%H:%M UTC", tm_info);
    else snprintf(clock_buf, sizeof(clock_buf), "--:-- UTC");
    read_mem_summary(mem_buf, sizeof(mem_buf));
    read_first_line("/var/lib/nexus/boot-count", boot_buf, sizeof(boot_buf));
    read_first_line("/etc/hostname", host_buf, sizeof(host_buf));
    snprintf(status_right, sizeof(status_right), "BOOT #%s  |  %s  |  %s", boot_buf, mem_buf, clock_buf);

    draw_text(c, 20, 13, "NEXUS OS 0.3.0", 2, TEAL);
    draw_text(c, c->width - (int)strlen(status_right) * 12 - 20, 13, status_right, 2, MUTED);

    /* Header */
    draw_text(c, 24, 62, "ATLAS MOBILE SHELL", 3, FG);
    char sub[128];
    snprintf(sub, sizeof(sub), "HOST: %s  |  ARM64 VIRTIO-GPU  |  ARROWS + ENTER  |  ESC/Q EXIT", host_buf);
    draw_text(c, 24, 96, sub, 2, MUTED);

    if (active_app >= 0) {
        int px = 24, py = 132, pw = c->width - 48, ph = c->height - 172;
        fill_rect(c, px, py, pw, ph, CARD);
        draw_border(c, px, py, pw, ph, 2, APP_ACCENTS[active_app]);
        draw_text(c, px + 20, py + 18, APP_TITLES[active_app], 3, APP_ACCENTS[active_app]);
        draw_text(c, px + pw - 210, py + 22, "ESC: BACK", 2, MUTED);
        fill_rect(c, px + 16, py + 52, pw - 32, 1, BORDER);

        /* Render captured command lines clipped cleanly to card height */
        int lx = px + 20, ly = py + 68;
        const char *p = app_output;
        char line[140];
        while (*p && ly + 18 < py + ph - 12) {
            int i = 0;
            while (*p && *p != '\n' && i < 110) line[i++] = *p++;
            line[i] = '\0';
            while (*p && *p != '\n') p++;
            if (*p == '\n') p++;
            draw_text(c, lx, ly, line, 2, FG);
            ly += 20;
        }
    } else {
        /* 3x2 grid of interactive app tiles */
        int cols = 3, rows = 2;
        int gap = 20;
        int gx = 24, gy = 140;
        int tw = (c->width - gx * 2 - gap * (cols - 1)) / cols;
        int th = (c->height - gy - 68 - gap * (rows - 1)) / rows;
        if (th > 200) th = 200;

        for (int i = 0; i < 6; i++) {
            int col = i % cols;
            int row = i / cols;
            int x = gx + col * (tw + gap);
            int y = gy + row * (th + gap);
            fill_rect(c, x, y, tw, th, CARD);
            if (i == selected) {
                draw_border(c, x, y, tw, th, 3, APP_ACCENTS[i]);
            } else {
                draw_border(c, x, y, tw, th, 1, BORDER);
            }
            fill_rect(c, x + 22, y + 24, 44, 44, APP_ACCENTS[i]);
            char mono[2] = {APP_TITLES[i][0], '\0'};
            draw_text(c, x + 36, y + 36, mono, 3, BG);
            draw_text(c, x + 22, y + 88, APP_TITLES[i], 2, FG);
            draw_text(c, x + 22, y + 114, APP_SUBS[i], 2, MUTED);
        }
    }

    /* Home indicator bar */
    int bw = 180;
    fill_rect(c, (c->width - bw) / 2, c->height - 22, bw, 6, TEAL);
}

static int dump_ppm(const Canvas *c, const char *path) {
    FILE *f = fopen(path, "wb");
    if (!f) return -1;
    fprintf(f, "P6\n%d %d\n255\n", c->width, c->height);
    for (int i = 0; i < c->width * c->height; i++) {
        uint32_t px = c->pixels[i];
        uint8_t rgb[3] = {(uint8_t)((px >> 16) & 0xFF), (uint8_t)((px >> 8) & 0xFF), (uint8_t)(px & 0xFF)};
        fwrite(rgb, 1, 3, f);
    }
    fclose(f);
    return 0;
}

static void blit_fb(const Canvas *c, uint8_t *fb_mem, const struct fb_fix_screeninfo *finfo, const struct fb_var_screeninfo *vinfo) {
    int bpp = vinfo->bits_per_pixel / 8;
    for (int y = 0; y < c->height; y++) {
        uint8_t *dst = fb_mem + (size_t)y * finfo->line_length;
        const uint32_t *src = c->pixels + y * c->width;
        if (bpp == 4) {
            memcpy(dst, src, (size_t)c->width * 4);
        } else if (bpp == 2) {
            uint16_t *d16 = (uint16_t *)dst;
            for (int x = 0; x < c->width; x++) {
                uint32_t p = src[x];
                d16[x] = (uint16_t)((((p >> 19) & 0x1F) << 11) | (((p >> 10) & 0x3F) << 5) | ((p >> 3) & 0x1F));
            }
        }
    }
}

static int open_evdev_keyboard(void) {
    for (int i = 0; i < 8; i++) {
        char path[32];
        snprintf(path, sizeof(path), "/dev/input/event%d", i);
        int fd = open(path, O_RDONLY | O_NONBLOCK);
        if (fd >= 0) return fd;
    }
    return -1;
}

int main(int argc, char **argv) {
    const char *dump_path = NULL;
    int dump_only = 0;
    for (int i = 1; i < argc; i++) {
        if (strcmp(argv[i], "--dump-ppm") == 0 && i + 1 < argc) {
            dump_path = argv[++i];
            dump_only = 1;
        }
    }

    int fb_fd = open("/dev/fb0", O_RDWR);
    struct fb_fix_screeninfo finfo;
    struct fb_var_screeninfo vinfo;
    uint8_t *fb_mem = NULL;
    size_t fb_size = 0;

    Canvas c = {1024, 600, NULL};
    if (fb_fd >= 0 && ioctl(fb_fd, FBIOGET_FSCREENINFO, &finfo) == 0 && ioctl(fb_fd, FBIOGET_VSCREENINFO, &vinfo) == 0) {
        c.width = (int)vinfo.xres;
        c.height = (int)vinfo.yres;
        fb_size = (size_t)finfo.line_length * vinfo.yres;
        fb_mem = mmap(NULL, fb_size, PROT_READ | PROT_WRITE, MAP_SHARED, fb_fd, 0);
        if (fb_mem == MAP_FAILED) fb_mem = NULL;
    }

    c.pixels = calloc((size_t)c.width * (size_t)c.height, sizeof(uint32_t));
    if (!c.pixels) return 1;

    int selected = 0;
    int active_app = -1;
    char app_output[4096];
    app_output[0] = '\0';

    if (dump_only) {
        render_ui(&c, selected, active_app, app_output);
        if (fb_mem) blit_fb(&c, fb_mem, &finfo, &vinfo);
        int rc = dump_ppm(&c, dump_path);
        printf("NEXUS_SHELL_DUMP=%s size=%dx%d fb=%s rc=%d\n",
               dump_path, c.width, c.height, fb_mem ? "ok" : "virtual", rc);
        free(c.pixels);
        if (fb_mem) munmap(fb_mem, fb_size);
        if (fb_fd >= 0) close(fb_fd);
        return rc == 0 ? 0 : 1;
    }

    if (!fb_mem) {
        fprintf(stderr, "nexus-shell: /dev/fb0 unavailable (boot with virtio-gpu or use --dump-ppm <path>)\n");
        free(c.pixels);
        if (fb_fd >= 0) close(fb_fd);
        return 1;
    }

    int kbd_fd = open_evdev_keyboard();
    int running = 1;
    while (running) {
        render_ui(&c, selected, active_app, app_output);
        blit_fb(&c, fb_mem, &finfo, &vinfo);

        fd_set fds;
        FD_ZERO(&fds);
        int maxfd = -1;
        if (kbd_fd >= 0) { FD_SET(kbd_fd, &fds); maxfd = kbd_fd; }
        struct timeval tv = {1, 0};
        if (select(maxfd + 1, maxfd >= 0 ? &fds : NULL, NULL, NULL, &tv) > 0 && kbd_fd >= 0 && FD_ISSET(kbd_fd, &fds)) {
            struct input_event ev;
            while (read(kbd_fd, &ev, sizeof(ev)) == (ssize_t)sizeof(ev)) {
                if (ev.type != EV_KEY || ev.value != 1) continue;
                if (active_app >= 0) {
                    if (ev.code == KEY_ESC || ev.code == KEY_Q || ev.code == KEY_BACKSPACE) {
                        active_app = -1;
                    }
                    continue;
                }
                switch (ev.code) {
                    case KEY_RIGHT: selected = (selected + 1) % 6; break;
                    case KEY_LEFT:  selected = (selected + 5) % 6; break;
                    case KEY_DOWN:  selected = (selected + 3) % 6; break;
                    case KEY_UP:    selected = (selected + 3) % 6; break;
                    case KEY_ESC:
                    case KEY_Q:
                        running = 0;
                        break;
                    case KEY_ENTER:
                        if (selected == 5) {
                            running = 0;
                        } else {
                            active_app = selected;
                            const char *cmds[5] = {
                                "/usr/bin/nexus-info 2>&1",
                                "/usr/bin/nexus-health 2>&1",
                                "/usr/bin/nexus-svc list 2>&1",
                                "/usr/bin/nexus-pkg list 2>&1",
                                "df -h / /var/lib/nexus 2>&1"
                            };
                            run_cmd_capture(cmds[selected], app_output, sizeof(app_output));
                        }
                        break;
                    default: break;
                }
            }
        }
    }

    if (kbd_fd >= 0) close(kbd_fd);
    free(c.pixels);
    munmap(fb_mem, fb_size);
    close(fb_fd);
    return 0;
}
