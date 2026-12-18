// The page opens trips through this class. Keep the running one for the
// native side. Nothing of the web class is replaced.
import {Game as WebGame} from '../../../../src/game.ts'

export let current
export class Game extends WebGame{
  constructor(...args){
    super(...args)
    current=this
  }
  dispose(...args){
    super.dispose(...args)
    if(current===this)current=undefined
  }
}
