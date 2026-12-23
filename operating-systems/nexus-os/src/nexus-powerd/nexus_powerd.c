/*
 * nexus-powerd — Hardware power-button listener for NEXUS OS ARM64 QEMU virt.
 *
 * QEMU `virt` exposes QMP `system_powerdown` as a PL061 GPIO `KEY_POWER` (116)
 * event through `gpio-keys` (`/dev/input/event*`). This tiny daemon monitors all
 * input event devices and invokes `/sbin/poweroff` cleanly so SysV `rcK` records
 * `STOP` in persistent boot history and unmounts `ext4` cleanly.
 */

#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <linux/input.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/select.h>
#include <unistd.h>

static volatile sig_atomic_t g_running = 1;

static void handle_sig(int sig) {
    (void)sig;
    g_running = 0;
}

int main(void) {
    signal(SIGTERM, handle_sig);
    signal(SIGINT, handle_sig);

    int fds[16];
    int nfds = 0;

    for (int i = 0; i < 16; i++) {
        char path[32];
        snprintf(path, sizeof(path), "/dev/input/event%d", i);
        int fd = open(path, O_RDONLY | O_NONBLOCK);
        if (fd >= 0) {
            fds[nfds++] = fd;
        }
    }

    if (nfds == 0) {
        fprintf(stderr, "nexus-powerd: no /dev/input/event* devices found\n");
        return 1;
    }

    while (g_running) {
        fd_set rfds;
        FD_ZERO(&rfds);
        int maxfd = -1;
        for (int i = 0; i < nfds; i++) {
            FD_SET(fds[i], &rfds);
            if (fds[i] > maxfd) maxfd = fds[i];
        }
        struct timeval tv = {2, 0};
        int ready = select(maxfd + 1, &rfds, NULL, NULL, &tv);
        if (ready <= 0) continue;

        for (int i = 0; i < nfds; i++) {
            if (!FD_ISSET(fds[i], &rfds)) continue;
            struct input_event ev;
            while (read(fds[i], &ev, sizeof(ev)) == (ssize_t)sizeof(ev)) {
                if (ev.type == EV_KEY && ev.code == KEY_POWER && ev.value == 1) {
                    fprintf(stderr, "NEXUS_OS_POWER_BUTTON_PRESSED\n");
                    fflush(stderr);
                    for (int j = 0; j < nfds; j++) close(fds[j]);
                    execl("/sbin/poweroff", "poweroff", (char *)NULL);
                    return 127;
                }
            }
        }
    }

    for (int i = 0; i < nfds; i++) close(fds[i]);
    return 0;
}
