#include "larp_metal.h"
#include <arpa/inet.h>
#include <netinet/in.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

static void handle_client(int fd, LarpMetalDevice* dev, const LarpMetalInfo* info) {
    char buf[1024];
    LarpMetalArchive* arch = NULL;
    char arch_path[512] = {0};

    for (;;) {
        ssize_t n = recv(fd, buf, sizeof(buf) - 1, 0);
        if (n <= 0) break;
        buf[n] = '\0';

        char* line = buf;
        while (line && *line) {
            char* nl = strchr(line, '\n');
            if (nl) *nl = '\0';
            size_t len = strlen(line);
            if (len > 0 && line[len - 1] == '\r') line[len - 1] = '\0';

            if (strcmp(line, "PING") == 0) {
                const char* resp = "PONG\n";
                send(fd, resp, strlen(resp), 0);
            } else if (strcmp(line, "INFO") == 0) {
                char resp[256];
                snprintf(resp, sizeof(resp), "INFO uma=%u rt=%u rec_bytes=%llu name=%s\n",
                         info->has_unified_memory,
                         info->supports_raytracing,
                         (unsigned long long)info->recommended_working_set_bytes,
                         info->name);
                send(fd, resp, strlen(resp), 0);
            } else if (strncmp(line, "ARCHIVE_OPEN ", 13) == 0) {
                const char* path = line + 13;
                if (arch) larp_metal_archive_release(arch);
                snprintf(arch_path, sizeof(arch_path), "%s", path);
                arch = larp_metal_archive_open(dev, arch_path);
                const char* resp = arch ? "OK\n" : "ERR\n";
                send(fd, resp, strlen(resp), 0);
            } else if (strcmp(line, "ARCHIVE_SAVE") == 0) {
                int ok = (arch && arch_path[0]) ? larp_metal_archive_save(arch, arch_path) : 0;
                const char* resp = ok ? "OK\n" : "ERR\n";
                send(fd, resp, strlen(resp), 0);
            } else if (strcmp(line, "QUIT") == 0) {
                if (arch) larp_metal_archive_release(arch);
                return;
            } else if (line[0] != '\0') {
                const char* resp = "ERR unknown\n";
                send(fd, resp, strlen(resp), 0);
            }

            line = nl ? (nl + 1) : NULL;
        }
    }
    if (arch) larp_metal_archive_release(arch);
}

int main(int argc, char** argv) {
    int port = 19847;
    if (argc > 1) port = atoi(argv[1]);
    const char* env_port = getenv("LARP_METAL_PORT");
    if (env_port && env_port[0]) port = atoi(env_port);

    LarpMetalInfo info;
    LarpMetalDevice* dev = larp_metal_device_create(&info);
    if (!dev) {
        fprintf(stderr, "larp-metal-server: failed to create Metal device\n");
        return 1;
    }

    int srv = socket(AF_INET, SOCK_STREAM, 0);
    if (srv < 0) {
        perror("socket");
        larp_metal_device_release(dev);
        return 1;
    }

    int opt = 1;
    setsockopt(srv, SOL_SOCKET, SO_REUSEADDR, &opt, sizeof(opt));

    struct sockaddr_in addr;
    memset(&addr, 0, sizeof(addr));
    addr.sin_family = AF_INET;
    addr.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    addr.sin_port = htons((uint16_t)port);

    if (bind(srv, (struct sockaddr*)&addr, sizeof(addr)) < 0) {
        perror("bind");
        close(srv);
        larp_metal_device_release(dev);
        return 1;
    }
    if (listen(srv, 4) < 0) {
        perror("listen");
        close(srv);
        larp_metal_device_release(dev);
        return 1;
    }

    printf("larp-metal-server listening on 127.0.0.1:%d (%s, UMA=%u, rec=%.2f GiB)\n",
           port, info.name, info.has_unified_memory,
           (double)info.recommended_working_set_bytes / (1024.0 * 1024.0 * 1024.0));
    fflush(stdout);

    for (;;) {
        int client = accept(srv, NULL, NULL);
        if (client < 0) continue;
        handle_client(client, dev, &info);
        close(client);
    }

    close(srv);
    larp_metal_device_release(dev);
    return 0;
}
