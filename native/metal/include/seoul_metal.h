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

/* ---- Web scene (hidden WKWebView) ------------------------------------- */

/* The engine asks for scenes by calling handler with JavaScript for the
 * scene page (native/ios/SeoulMetal/SceneWebHost.swift), on the main thread.
 * script is valid during the call only. NULL removes the handler. Commands
 * sent before a handler exists are delivered when it is installed. */
typedef void (*SeoulMetalSceneHandler)(void *context, const char *script);
void seoul_metal_scene_set_handler(SeoulMetalSceneHandler handler, void *context);

/* Answer of the scene page. The bytes are copied. scene is the number which
 * seoul.open received; 0 for answers of the page itself. Answers for a scene
 * which has since been replaced are dropped. */
#define SEOUL_METAL_SCENE_PROGRESS 0u /* UTF-8 text */
#define SEOUL_METAL_SCENE_READY 1u
#define SEOUL_METAL_SCENE_PACKET 2u /* .scn bytes */
#define SEOUL_METAL_SCENE_ERROR 3u /* UTF-8 text */
#define SEOUL_METAL_SCENE_LOST 4u /* WebKit's process ended */
#define SEOUL_METAL_SCENE_STATE 5u /* JSON of the running game, before its packet */
void seoul_metal_scene_event(uint32_t scene, uint32_t kind, const uint8_t *bytes, size_t len);

/* Experimental view of a web scene in a layer of its own, beside the engine.
 * pose_json has the fields of scripts/parity/poses.json. Install the scene
 * handler above first. frame returns SEOUL_METAL_FRAME_*. */
typedef struct SeoulMetalWebView SeoulMetalWebView;
SeoulMetalWebView *seoul_metal_web_create(void *layer, uint32_t width_px, uint32_t height_px,
                                          const char *resource_dir, const char *pose_json);
uint32_t seoul_metal_web_frame(SeoulMetalWebView *view, uint32_t width_px, uint32_t height_px,
                               double timestamp_s);
/* {"status":text,"ready":bool,"packets":n,"losses":n,
 *  "apply_ms":[median,p95,max],"render_ms":[...]} */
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
