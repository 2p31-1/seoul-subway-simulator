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

// 경계를 넘을 때 새로 만드는 것을 프레임마다 이만큼씩 나눠 만든다(ms).
host.pace.ms=4
useWorld((...args)=>host.adopt(new host.RailWorld(...args)))
