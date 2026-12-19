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

typedef struct SeoulMetal SeoulMetal;

#define SEOUL_METAL_ABI_VERSION 1u
uint32_t seoul_metal_abi_version(void);

/* ---- Lifecycle -------------------------------------------------------- */

/* layer: CAMetalLayer* passed unretained; the host keeps it alive until
 *        seoul_metal_destroy. scale = contentScaleFactor.
 * resource_dir: bundle resource path; engine reads <resource_dir>/data/.
 * args_json: JSON array of macOS CLI options (e.g. ["--route","K3","--touch"])
 *        or NULL / "[]" for the route selector. --headless, --capture,
 *        --frames, --list and --help are rejected on iOS.
 * Returns NULL on failure; the reason is logged to stderr and can be read
 * with seoul_metal_last_error. */
SeoulMetal *seoul_metal_create(void *layer, uint32_t width_px, uint32_t height_px, float scale,
                               const char *resource_dir, const char *args_json);
void seoul_metal_destroy(SeoulMetal *engine);
/* Thread-local message of the last failed create (or empty). */
size_t seoul_metal_last_error(char *buf, size_t cap);

/* Physical pixels (already multiplied by renderScale, see below) and the
 * matching scale. Safe-area insets in points (top, left, bottom, right). */
void seoul_metal_resize(SeoulMetal *engine, uint32_t width_px, uint32_t height_px, float scale,
                        float inset_top, float inset_left, float inset_bottom, float inset_right);

/* Call once per CADisplayLink tick. Advances the simulation (dt is derived
 * from consecutive timestamps and capped at 0.1 s) and renders. Returns the
 * SEOUL_METAL_FRAME_* outcome. Cheap when nothing changed. */
#define SEOUL_METAL_FRAME_PRESENTED 0u
#define SEOUL_METAL_FRAME_SKIPPED 1u /* idle, suspended, occluded or retry next tick */
#define SEOUL_METAL_FRAME_ERROR 2u
uint32_t seoul_metal_frame(SeoulMetal *engine, double timestamp_s);

/* false: willResignActive / didEnterBackground. Stops audio, releases held
 * keys and pointers, releases the drawable surface (no Metal work while in
 * the background). true: foreground again; the surface is recreated. */
void seoul_metal_set_active(SeoulMetal *engine, bool active);

/* didReceiveMemoryWarning: 1 = warning, 2 = critical. */
void seoul_metal_memory_warning(SeoulMetal *engine, uint32_t level);

/* Touch hosts: bands of the view covered by native controls, in points
 * from each edge (top, left, bottom, right). With touch on ("--touch" or
 * {"cmd":"touch","on":true}) the HUD shows information only (no button art,
 * no keyboard hints, HUD taps are ignored) inside the safe area minus these
 * bands, never below a legible size. Call again whenever the controls
 * change (screen mode, rotation, controls hidden). */
void seoul_metal_set_overlay_insets(SeoulMetal *engine, float top, float left, float bottom,
                                    float right);

/* ---- Input ------------------------------------------------------------ */

#define SEOUL_METAL_MOD_SHIFT (1u << 0)
#define SEOUL_METAL_MOD_CTRL (1u << 1)
#define SEOUL_METAL_MOD_ALT (1u << 2)
#define SEOUL_METAL_MOD_CMD (1u << 3)

/* hid_usage: USB HID keyboard usage (UIKeyboardHIDUsage), e.g. W=0x1A.
 * Key repeat is detected by the engine (pressed twice without release).
 * On-screen buttons send the same codes as the macOS keyboard map. */
void seoul_metal_key(SeoulMetal *engine, uint16_t hid_usage, bool pressed, uint32_t modifiers);

/* Primary pointer / single touch in view points.
 * phase: 0 down, 1 move, 2 up, 3 cancel. Behaves like the macOS left
 * mouse button: tap = HUD click (menus, pause menu, map), drag = look. */
#define SEOUL_METAL_POINTER_DOWN 0u
#define SEOUL_METAL_POINTER_MOVE 1u
#define SEOUL_METAL_POINTER_UP 2u
#define SEOUL_METAL_POINTER_CANCEL 3u
void seoul_metal_pointer(SeoulMetal *engine, uint32_t phase, float x_pt, float y_pt);
/* Look delta in points (same sense as a mouse drag). */
void seoul_metal_look(SeoulMetal *engine, float dx_pt, float dy_pt);
/* Scroll-wheel lines, positive = up (zoom in / previous item). */
void seoul_metal_zoom(SeoulMetal *engine, float wheel_lines);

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
 * (3 s at most). Call it in didEnterBackground and on interruptions. */
void seoul_metal_app_set_active(const SeoulMetalApp *app, bool active);

/* Every finger under its own id; phase as SEOUL_METAL_POINTER_*. */
void seoul_metal_app_touch(const SeoulMetalApp *app, uint32_t phase, uint32_t id, float x_pt, float y_pt,
                           double timestamp_s);
/* Trackpad or mouse wheel; down and right are positive. */
void seoul_metal_app_wheel(const SeoulMetalApp *app, float x_pt, float y_pt, float dx_pt, float dy_pt);
/* Hardware keyboard. characters: what the key types (UIKey.characters).
 * False for keys the engine does not know. */
bool seoul_metal_app_key(const SeoulMetalApp *app, uint16_t hid_usage, const char *characters, bool pressed,
                         uint32_t modifiers);
/* Content of the focused field after the system keyboard changed it. */
void seoul_metal_app_set_field(const SeoulMetalApp *app, const char *value);
void seoul_metal_app_end_editing(const SeoulMetalApp *app);

/* Collect the elements of the page (VoiceOver, UI tests). */
void seoul_metal_app_describe(const SeoulMetalApp *app, bool on);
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
 *   "links":"goes up"},"frames":n,"first_s":[page,trip],
 *  "open_ms":[line read,surroundings built,first picture],
 *  "page_ms":[median,p95,max],"draw_ms":[..],"gpu_ms":[..]} */
size_t seoul_metal_app_state_json(const SeoulMetalApp *app, char *buf, size_t cap);
/* [{"id":n,"kind":"button|link|field|select|range|toggle|text","label":"..",
 *   "value":"..","rect":[x,y,w,h],"disabled":bool,"on":bool}] */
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

/* ---- State and commands ---------------------------------------------- */

/* Snapshot of the session for native UI (poll ~4 Hz). See docs in
 * native/metal/src/ios.rs for the field list; absent fields mean unknown. */
size_t seoul_metal_state_json(SeoulMetal *engine, char *buf, size_t cap);

/* Static catalog for native pickers:
 * {"routes":[{"key":0,"code":"K3","dir":1,"name":"...","title":"...",
 *   "stops":[{"index":0,"code":"..","name":"..","serve":true}],
 *   "default_stop":0}],"views":["cab",...]} */
size_t seoul_metal_catalog_json(SeoulMetal *engine, char *buf, size_t cap);

/* High-level commands as a JSON object; returns true when applied.
 *  {"cmd":"start","route":key,"stop":index,"time":"HH:MM","follow":bool}
 *  {"cmd":"selector","route":key,"stop":index,"time":"HH:MM"}  (menu preview)
 *  {"cmd":"menu","open":bool}   {"cmd":"map","open":bool}
 *  {"cmd":"view","view":"cab"}  {"cmd":"notch","value":-9..5}
 *  {"cmd":"doors"} {"cmd":"dispatch"} {"cmd":"pause","on":bool}
 *  {"cmd":"help","on":bool} {"cmd":"reverser","value":1|0|-1}
 *  {"cmd":"touch","on":bool} (compact touch HUD hints when supported) */
bool seoul_metal_command(SeoulMetal *engine, const char *json);

/* ---- Settings --------------------------------------------------------- */

#define SEOUL_METAL_CAP_AUDIO (1u << 0)
#define SEOUL_METAL_CAP_HUD (1u << 1)
#define SEOUL_METAL_CAP_RENDER_OPTIONS (1u << 2)
#define SEOUL_METAL_CAP_SESSION (1u << 3)
#define SEOUL_METAL_CAP_AUDIO_VOLUME (1u << 4)
uint32_t seoul_metal_capabilities(SeoulMetal *engine);

/* [{"id":"msaa","title":"..","kind":"choice","choices":["끔","4x"],"value":1},
 *  {"id":"reflections","title":"..","kind":"toggle","value":1}, ...]
 * Only options the renderer actually applies are listed. */
size_t seoul_metal_render_options_json(SeoulMetal *engine, char *buf, size_t cap);
/* toggle: 0/1, choice: index. Returns the value actually applied (clamped)
 * or -1 for an unknown id. */
int32_t seoul_metal_set_render_option(SeoulMetal *engine, const char *id, int32_t value);
/* Render scale is applied by the host: pass width_px/height_px already
 * multiplied by renderScale and scale = contentScaleFactor * renderScale to
 * seoul_metal_resize. Do not set CAMetalLayer.drawableSize yourself; the
 * engine configures it. This returns the device-recommended renderScale
 * (0.5...1.0) for the first launch. */
float seoul_metal_recommended_render_scale(SeoulMetal *engine);
/* volume 0...1 is honoured only with SEOUL_METAL_CAP_AUDIO_VOLUME. */
void seoul_metal_set_audio(SeoulMetal *engine, float master_volume, bool muted);
void seoul_metal_set_hud_visible(SeoulMetal *engine, bool visible);

/* Opaque session bytes (UTF-8 JSON) for state restoration. Same buffer
 * convention as the *_json getters. */
size_t seoul_metal_session_snapshot(SeoulMetal *engine, uint8_t *buf, size_t cap);
bool seoul_metal_session_restore(SeoulMetal *engine, const uint8_t *bytes, size_t len);

#ifdef __cplusplus
}
#endif

#endif
