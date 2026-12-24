import * as T from 'three'
import {canvasMap} from '../materials.ts'
import type {Batch} from '../geometry.ts'

/** Side of the picture in metres, 16 tiles of about 53 mm (#2176, #2713). */
export const mosaicPitch=.85
// Small glass tiles in pale, grey-green and dark green, mixed without a
// pattern, on the posts of Campus Town. Their order is an estimate.
export function mosaic(b:Batch){
  const key='mosaic-tile'
  if(!b.kit.has(key)){
    const n=16,map=canvasMap(256,256,(p,w,h)=>{
      p.fillStyle='#8d9186';p.fillRect(0,0,w,h)
      for(let i=0;i<n*n;i++){
        const q=(i*7919+(i>>4)*3571+(i%n)*(i>>4)*127)%101
        p.fillStyle=q<44?'#cdd2bc':q<58?'#b4bca4':q<76?'#8a9b86':q<90?'#5f7166':'#414f49'
        p.fillRect(i%n*w/n+1,Math.floor(i/n)*h/n+1,w/n-2,h/n-2)
      }
    })
    map.wrapS=map.wrapT=T.RepeatWrapping
    b.kit.keep(map);b.kit.set(key,new T.MeshStandardMaterial({map,roughness:.32}))
  }
  return key
}
