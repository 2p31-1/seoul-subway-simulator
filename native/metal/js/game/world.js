// src/game.ts constructs RailWorld from here. The embedding chooses between
// the complete scene and its cameras alone.
import {CameraWorld} from './camera.js'

const cameras=(...args)=>new CameraWorld(...args)
let create=cameras
/** Called by the scene host before a trip starts. Without a factory only
 * the cameras run, which is enough for the interface. */
export function useWorld(factory=cameras){create=factory}
// A constructor may return another object. `new RailWorld()` does here.
export class RailWorld{
  constructor(...args){return create(...args)}
}
