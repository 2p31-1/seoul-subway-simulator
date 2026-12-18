// The scene host records paths for renderers without canvas pixels. Here the
// canvases draw at once and need the native paths.
import {Path2D} from './dom.js'
globalThis.Path2D=Path2D
