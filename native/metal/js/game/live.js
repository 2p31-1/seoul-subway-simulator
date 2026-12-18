// The complete application in one context: page, interface and web scene.
// `./dom.js` is the native document here (plugin.mjs). It and the page come
// first, so the scene host finds a working browser and only wraps the
// canvases it needs to watch.
import './page.js'
import './picture.js'
import '../host/dom.js'
import './paths.js'
import '../ui/input.js'
import './index.js'
import '../host/index.js'
import {useWorld} from './world.js'

useWorld((...args)=>host.adopt(new host.RailWorld(...args)))
