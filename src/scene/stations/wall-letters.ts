import * as T from 'three'
import type {Batch} from '../geometry.ts'
import {canvasMap,type Surfaces} from '../materials.ts'
import {stationFont} from '../koreanSigns.ts'

// Express Bus Terminal: the name is cut into two stripes of the wall, brown on
// the pale one and pale on the brown one below it. Read from the photographs
// linked in docs/seoul-line34-platforms.md. Spacing along the wall is an estimate.
export const lettersKey='wall-letters'
const lines=['고속버스터미널','BUS TERMINAL'],brown='#7b5846',pale='#d0c0ab'
/** Length of the print in stripe widths. */
const run=7.8
export function letterMaterial(kit:Surfaces){
  const map=kit.keep(canvasMap(1024,256,(c,w,h)=>{
    c.clearRect(0,0,w,h);c.textAlign='left';c.textBaseline='alphabetic'
    const put=(t:string,x:number,base:number,width:number,tall:number,color:string)=>{
      c.font='700 100px '+stationFont(false,t)
      const m=c.measureText(t),up=m.actualBoundingBoxAscent||74,down=m.actualBoundingBoxDescent||0
      c.save();c.translate(x,base);c.scale(width/(m.width||400),tall/(up+down));c.fillStyle=color;c.fillText(t,0,-down);c.restore()
    }
    put(lines[0],6,h*.48,w*.93,h*.42,brown)
    put('BUS',w*.12,h*.95,w*.25,h*.4,pale);put('TERMINAL',w*.45,h*.95,w*.54,h*.4,pale)
  }))
  // `quad` counts U and V in lengths of the print.
  map.wrapS=map.wrapT=T.RepeatWrapping;map.repeat.set(1,run/2)
  kit.set(lettersKey,new T.MeshStandardMaterial({map,alphaTest:.5,roughness:.6}))
}

/** `d` and `y` are a point on the joint between the two stripes, the middle of
 * the print. `rise` is the slope of the stripes along the line and `stripe`
 * their width across. `out` points from the wall to the reader. */
export function wallLetters(b:Batch,d:number,x:number,y:number,rise:number,stripe:number,out:number,color:T.ColorRepresentation){
  const o=b.coord(d,x,y),east=b.coord(d+1,x,y).sub(o),front=b.coord(d,x+out,y).sub(o)
  // The reader's right hand, as a direction along the line.
  const right=Math.sign(new T.Vector3(0,1,0).cross(front).dot(east))||1
  const slope=rise*right,n=Math.hypot(1,slope),u=[right/n,slope/n],v=[-right*slope/n,1/n]
  const at=(p:number,q:number)=>b.coord(d+u[0]*p+v[0]*q,x,y+u[1]*p+v[1]*q),l=run*stripe/2
  b.quad(lettersKey,at(-l,-stripe),at(l,-stripe),at(l,stripe),at(-l,stripe),color,run*stripe)
}
