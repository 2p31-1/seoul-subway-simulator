import * as T from 'three'
import {canvasMap} from '../materials.ts'
import type {Batch} from '../geometry.ts'

// Upright tiles in pairs between deep dark joints, in courses of about .36 m
// (#6093 at Bupyeong Market). Sizes are estimates.
export function slats(b:Batch){
  const key='slat-tile'
  if(!b.kit.has(key)){
    const map=canvasMap(256,256,(p,w,h)=>{
      p.fillStyle='#4f463a';p.fillRect(0,0,w,h)
      // Rows of the picture run up the wall: a sweep counts across its profile.
      for(let i=0;i<6;i++){
        const v=[250,240,246,236,252,242][i]
        p.fillStyle=`rgb(${v},${v},${v})`;p.fillRect(4,i*h/6+(i%2?2:8),w-8,h/6-10)
      }
    })
    map.wrapS=map.wrapT=T.RepeatWrapping
    b.kit.keep(map);b.kit.set(key,new T.MeshStandardMaterial({map,roughness:.36}))
  }
  return key
}

const shafts=new Map<string,T.BufferGeometry>()
/** Unit post faced with those tiles, standing upright. Whole tiles go round. */
export function slatShaft(radius:number,height:number){
  const around=Math.round(2*Math.PI*radius/.42),up=height/.36,key=around+'/'+up
  let shape=shafts.get(key)
  if(!shape){
    shape=new T.CylinderGeometry(.5,.5,1,28,1)
    const uv=shape.getAttribute('uv')
    for(let i=0;i<uv.count;i++)uv.setXY(i,uv.getY(i)*up,uv.getX(i)*around)
    shafts.set(key,shape)
  }
  return shape
}
