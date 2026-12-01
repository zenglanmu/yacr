/*
 * egl-config-fallback.c - local environment workaround, NOT part of the bundle.
 *
 * The Flatpak runtime `org.gnome.Platform//51` carries Mesa 26.08
 * (`org.freedesktop.Platform.GL.default//26.08`), whose EGL configs no longer
 * advertise GLES1 (`EGL_OPENGL_ES_BIT`). GTK 3.24 calls `eglChooseConfig()`
 * *without* `EGL_RENDERABLE_TYPE`, so EGL applies its default API - GLES1 - and
 * matches nothing:
 *
 *   ** (yacr:2): WARNING **: Disabled hardware acceleration because GTK failed to
 *   initialize GL: No available configurations for the given pixel format.
 *
 * GTK then runs without GL, WebKit cannot run its accelerated compositor, and the
 * transparent `native-below` WebView (GTK toplevel cleared to alpha, native CAD
 * `wl_subsurface` below it) stops presenting after its first frame: the whole
 * chrome becomes fully transparent and the desktop shows through. See
 * docs/flatpak.md section 7 for the measured evidence.
 *
 * This shim retries such a request with the API that is actually bound
 * (`eglQueryAPI()`), and only when the unmodified request matched nothing, so a
 * host whose EGL still offers GLES1 configs is unaffected. It prints one
 * `[eglfix]` line per retry; nothing happens silently.
 *
 * Build and apply (user scope, no bundle change):
 *
 *   gcc -shared -fPIC -O2 packaging/flatpak/egl-config-fallback.c \
 *       -o ~/.local/lib/yacr/eglfix.so -ldl
 *   flatpak override --user \
 *       --env=LD_PRELOAD=$HOME/.local/lib/yacr/eglfix.so \
 *       io.github.zenglanmu.yacr
 *
 * Remove the override *before* deleting the library (a dangling LD_PRELOAD makes
 * every launch fail):
 *
 *   flatpak override --user --unset-env=LD_PRELOAD io.github.zenglanmu.yacr
 *
 * GTK resolves `eglChooseConfig` through `dlsym` on its own `libEGL.so.1` handle,
 * so the shim interposes `dlopen`/`dlsym` rather than the symbol itself.
 */

#define _GNU_SOURCE
#include <EGL/egl.h>
#include <EGL/eglext.h>
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void *(*real_dlopen)(const char *, int);
static void *(*real_dlsym)(void *, const char *);
static void *egl_handle;

static EGLBoolean (*real_choose)(EGLDisplay, const EGLint *, EGLConfig *, EGLint, EGLint *);
static EGLenum (*real_query_api)(void);

static void resolve(void) {
    if (!real_dlopen) real_dlopen = dlvsym(RTLD_NEXT, "dlopen", "GLIBC_2.34");
    if (!real_dlsym) real_dlsym = dlvsym(RTLD_NEXT, "dlsym", "GLIBC_2.34");
    if (!egl_handle) egl_handle = real_dlopen("libEGL.so.1", RTLD_NOW | RTLD_GLOBAL);
    if (egl_handle && !real_choose) real_choose = real_dlsym(egl_handle, "eglChooseConfig");
    if (egl_handle && !real_query_api) real_query_api = real_dlsym(egl_handle, "eglQueryAPI");
}

static int has_renderable(const EGLint *attribs) {
    if (!attribs) return 0;
    for (int i = 0; attribs[i] != EGL_NONE; i += 2)
        if (attribs[i] == EGL_RENDERABLE_TYPE) return 1;
    return 0;
}

static EGLBoolean choose_with(EGLDisplay dpy, const EGLint *attribs, EGLConfig *configs,
                              EGLint size, EGLint *num, EGLint api) {
    int count = 0;
    while (attribs && attribs[count] != EGL_NONE) count++;
    EGLint *patched = malloc((count + 3) * sizeof(EGLint));
    if (!patched) return EGL_FALSE;
    memcpy(patched, attribs, count * sizeof(EGLint));
    patched[count] = EGL_RENDERABLE_TYPE;
    patched[count + 1] = api;
    patched[count + 2] = EGL_NONE;
    EGLBoolean ok = real_choose(dpy, patched, configs, size, num);
    free(patched);
    return ok;
}

static EGLBoolean wrap_choose(EGLDisplay dpy, const EGLint *attribs, EGLConfig *configs,
                              EGLint size, EGLint *num) {
    resolve();
    if (!real_choose) return EGL_FALSE;
    if (has_renderable(attribs)) return real_choose(dpy, attribs, configs, size, num);

    EGLint present = 0;
    if (real_choose(dpy, attribs, NULL, 0, &present) && present > 0)
        return real_choose(dpy, attribs, configs, size, num);

    EGLenum api = real_query_api ? real_query_api() : EGL_NONE;
    const EGLint candidates[3] = {EGL_OPENGL_BIT, EGL_OPENGL_ES2_BIT, 0x00000040 /* ES3 */};
    int order[3];
    int n_order = 0;
    if (api == EGL_OPENGL_API) {
        order[n_order++] = 0;
    } else if (api == EGL_OPENGL_ES_API) {
        order[n_order++] = 1;
        order[n_order++] = 2;
    } else {
        order[n_order++] = 0;
        order[n_order++] = 1;
        order[n_order++] = 2;
    }
    for (int i = 0; i < n_order; i++) {
        EGLint n = 0;
        if (choose_with(dpy, attribs, NULL, 0, &n, candidates[order[i]]) && n > 0) {
            fprintf(stderr,
                    "[eglfix] eglChooseConfig without EGL_RENDERABLE_TYPE matched nothing; "
                    "retry api=0x%x n=%d\n",
                    candidates[order[i]], n);
            return choose_with(dpy, attribs, configs, size, num, candidates[order[i]]);
        }
    }
    fprintf(stderr, "[eglfix] eglChooseConfig: no configuration for any API either\n");
    return real_choose(dpy, attribs, configs, size, num);
}

void *dlopen(const char *file, int mode) {
    resolve();
    return real_dlopen(file, mode);
}

void *dlsym(void *handle, const char *name) {
    resolve();
    if (strcmp(name, "eglChooseConfig") == 0 && real_choose)
        return (void *)wrap_choose;
    return real_dlsym(handle, name);
}
