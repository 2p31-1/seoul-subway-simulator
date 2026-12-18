// src/game.ts constructs RailWorld from here. The embedding chooses between
// the complete scene and its cameras alone.
import {CameraWorld} from './camera.js'

let create=(...args)=>new CameraWorld(...args)
/** Called by the scene host before a trip starts. */
export function useWorld(factory){create=factory}
// A constructor may return another object. `new RailWorld()` does here.
export class RailWorld{
  constructor(...args){return create(...args)}
}
