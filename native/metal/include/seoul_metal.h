/*
 * SeoulMetal engine C ABI (Rust staticlib libseoul_metal.a).
 *
 * Threading: every function must be called on the main thread (the thread
 * that owns the UIView / CAMetalLayer). Handles are not thread-safe.
 * Units: sizes in physical pixels unless the name ends in _pt (UIKit points).
 * Time: seconds (double), CADisplayLink.targetTimestamp / CACurrentMediaTime.
 * Strings: UTF-8. Buffer getters write at most cap bytes plus a NUL and
 * return the length required (excluding NUL); if the return value >= cap,
 * nothing was written - retry with a larger buffer.
 */
#ifndef SEOUL_METAL_H
#define SEOUL_METAL_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Phases of a pointer. */
#define SEOUL_METAL_POINTER_DOWN 0u
#define SEOUL_METAL_POINTER_MOVE 1u
#define SEOUL_METAL_POINTER_UP 2u
#define SEOUL_METAL_POINTER_CANCEL 3u

/* ---- Whole game --------------------------------------------------------- */

/* The same game as the macOS window: scene, interface, operation and sound
 * come from the engine. The host passes on the layer, input and its life
 * cycle. Call from the main thread; only set_active(false), destroy and
 * create may take noticeable time. */
typedef struct SeoulMetalApp SeoulMetalApp;

/* layer: CAMetalLayer* which outlives the app. options_json:
 * {"resources":bundle path,"settings":file for the preferences,
 *  "query":"route=K3&station=..","width":px,"height":px,"scale":px per pt,
 *  "insets":[top,right,bottom,left] in pt,"silent":bool,
 *  "web":true for the web code in JavaScriptCore, to compare with} */
SeoulMetalApp *seoul_metal_app_create(void *layer, const char *options_json);
void seoul_metal_app_destroy(SeoulMetalApp *app);
void seoul_metal_app_resize(const SeoulMetalApp *app, uint32_t width_px, uint32_t height_px, float scale,
                            float inset_top, float inset_left, float inset_bottom, float inset_right);
/* Once per CADisplayLink tick. Ticks which come too fast are dropped. */
void seoul_metal_app_frame(const SeoulMetalApp *app, double timestamp_s);
/* false: pauses the trip and the sound and returns when the GPU is idle
 * (3 s at most). Call it in didEnterBackground. */
void seoul_metal_app_set_active(const SeoulMetalApp *app, bool active);
/* false: an interruption (call, alarm) has taken the sound. Pauses the trip;
 * the screen goes on and the player may resume it in silence. */
void seoul_metal_app_set_audible(const SeoulMetalApp *app, bool audible);

/* Every finger under its own id; phase as SEOUL_METAL_POINTER_*. */
void seoul_metal_app_touch(const SeoulMetalApp *app, uint32_t phase, uint32_t id, float x_pt, float y_pt,
                           double timestamp_s);
/* Trackpad or mouse wheel; down and right are positive. */
void seoul_metal_app_wheel(const SeoulMetalApp *app, float x_pt, float y_pt, float dx_pt, float dy_pt);
/* Hardware keyboard. characters: what the key types (UIKey.characters).
 * False for keys the engine does not know. */
bool seoul_metal_app_key(const SeoulMetalApp *app, uint16_t hid_usage, const char *characters, bool pressed,
                         uint32_t modifiers);
/* How much of the view the system keyboard covers from below, 0 without it. */
void seoul_metal_app_set_keyboard(const SeoulMetalApp *app, float height_pt);
/* Content of the focused field after the system keyboard changed it. */
void seoul_metal_app_set_field(const SeoulMetalApp *app, const char *value);
void seoul_metal_app_end_editing(const SeoulMetalApp *app);

/* A copy of the file which the user chose (asked), or which was sent to the
 * app. It is read before the next pictures and not needed after a second. */
void seoul_metal_app_file(const SeoulMetalApp *app, const char *path, bool asked);

/* Collect the elements of the page (VoiceOver, UI tests). */
void seoul_metal_app_describe(const SeoulMetalApp *app, bool on);
/* Scroll an element into view when VoiceOver comes to it. */
void seoul_metal_app_show(const SeoulMetalApp *app, uint32_t element);
/* Reduce Motion, a running screen reader and Increase Contrast. */
void seoul_metal_app_set_comfort(const SeoulMetalApp *app, bool still, bool steady, bool contrast);
/* What a finger on the lever should feel, once: 0 nothing, 1 a step,
 * 2 neutral, 3 emergency brake. */
uint32_t seoul_metal_app_haptic(const SeoulMetalApp *app);
/* What changed since the last call. */
#define SEOUL_METAL_APP_STATE (1u << 0)
#define SEOUL_METAL_APP_ELEMENTS (1u << 1)
uint32_t seoul_metal_app_news(const SeoulMetalApp *app);
/* {"state":{"screen":"select|loading|trip","stage":"on|pause|route|finish",
 *   "field":{"kind":"text|search|time","value":"..","rect":[x,y,w,h]},
 *   "error":"..","link":"https://.. or file in the bundle, to show when",
 *   "links":"goes up","file":"picture|preset to choose, or the path of a
 *   file to hand on, whenever","files":"goes up"},"frames":n,"first_s":[page,trip],
 *  "open_ms":[line read,surroundings built,first picture],
 *  "page_ms":[median,p95,max],"draw_ms":[..],"gpu_ms":[..]} */
size_t seoul_metal_app_state_json(const SeoulMetalApp *app, char *buf, size_t cap);
/* [{"id":n,"kind":"button|link|field|select|range|toggle|text","label":"..",
 *   "value":"..","rect":[x,y,w,h],"disabled":bool,"on":bool,
 *   "hidden":bool}], hidden: scrolled out of view, rect is what is left */
size_t seoul_metal_app_elements_json(const SeoulMetalApp *app, char *buf, size_t cap);

/* ---- Web scene --------------------------------------------------------- */

/* Draws scene packets (docs/metal-parity/scn-format.md) of the web page in
 * native/ios/Scene into a layer. All calls for one view come from the same
 * thread, which need not be the main thread. */
typedef struct SeoulMetalWebView SeoulMetalWebView;
SeoulMetalWebView *seoul_metal_web_create(void *layer, const char *resource_dir);
/* False if the packet could not be used. The page then has to send a
 * complete scene. */
bool seoul_metal_web_packet(SeoulMetalWebView *view, const uint8_t *bytes, size_t len);
/* Draws if the scene changed. The drawable has the size of the web canvas. */
bool seoul_metal_web_frame(SeoulMetalWebView *view);
/* {"error":text,"packets":n,"frames":n,"size":[w,h],"skipped":[text],
 *  "apply_ms":[median,p95,max],"render_ms":[...],"gpu_ms":[...]} */
size_t seoul_metal_web_status(const SeoulMetalWebView *view, char *buf, size_t cap);
void seoul_metal_web_destroy(SeoulMetalWebView *view);

#ifdef __cplusplus
}
#endif

#endif
