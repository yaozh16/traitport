/* Linux/glibc PIE launcher for a paired application image named EXECUTABLE.so. */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>

int main(void) {
    /* Resolve the installed executable, including launches through PATH or symlinks. */
    char *executable = realpath("/proc/self/exe", NULL);
    if (!executable) {
        perror("resolve application executable");
        return 1;
    }
    char *path = NULL;
    int length = asprintf(&path, "%s.so", executable);
    free(executable);
    if (length < 0) {
        perror("allocate application path");
        return 1;
    }
    void *image = dlopen(path, RTLD_NOW | RTLD_LOCAL);
    free(path);
    if (!image) {
        fprintf(stderr, "%s\n", dlerror());
        return 1;
    }
    int (*run)(void) = (int (*)(void))dlsym(image, "traitport_application_v1");
    if (!run) {
        fprintf(stderr, "%s\n", dlerror());
        return 1;
    }
    /* Keep code available for application threads, TLS destructors and exit handlers. */
    return run();
}
