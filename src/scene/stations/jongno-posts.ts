import * as T from 'three'
import type {Platform} from '../../course.ts'
import {canvasMap} from '../materials.ts'
import {stationFont} from '../koreanSigns.ts'
import {gapAt} from '../way.ts'
import {HALF,type Batch} from '../geometry.ts'

// Concrete posts between the two roads of the first subway section, opened
// in 1974. Jegi-dong (#25321), Sinseol-dong (#24550, #26287), Jongno 5-ga
// (#26037, #2773), Jongno 3-ga (#24915) and Jonggak (#24851, #25868). The
// pitch is estimated from the photographs: the first two stand closer.
const pitch:Record<string,number>={'125':3.2,'126':3.2,'129':4.5,'130':4.5,'131':4.5}
export const middlePosts=(line:string,code:string)=>line.startsWith('K1')?pitch[code]:undefined

function roundSign(b:Batch,st:Platform){
  if(typeof document==='undefined')return
  const {name,en,code}=st.stop,key='Jongno post '+code
  if(!b.kit.has(key)){
    const map=b.kit.keep(canvasMap(256,256,(g,w)=>{
      g.clearRect(0,0,w,w)
      g.fillStyle='#1d2f7c';g.beginPath();g.arc(128,128,126,0,Math.PI*2);g.fill()
      g.fillStyle='#f4f4f0';g.beginPath();g.arc(128,128,101,0,Math.PI*2);g.fill()
      g.fillStyle='#1d2f7c';g.beginPath();g.arc(128,66,26,0,Math.PI*2);g.fill()
      g.textAlign='center';g.textBaseline='middle'
      g.fillStyle='#ffffff';g.font='bold 27px '+stationFont(false,code);g.fillText(code,128,67)
      g.fillStyle='#17181c';g.font='bold 47px '+stationFont(false,name);g.fillText(name,128,127,176)
      g.font='600 20px '+stationFont(false,en);g.fillText(en,128,169,158)
    }))
    b.kit.set(key,new T.MeshStandardMaterial({map,alphaTest:.5,roughness:.55}))
  }
  b.ownSign(key)
  return key
}

export function jongnoPosts(b:Batch,st:Platform,a:number,z:number,f:number,y:number){
  const c=b.course,step=middlePosts(c.line.code,st.stop.code)
  if(!step)return
  const sign=roundSign(b,st),n=Math.floor((z-a-3)/step),first=(a+z)/2-(n-1)*step/2,every=Math.round(18/step)
  // Jongno 3-ga closes the space over the doors with satin maroon panels
  // (#271). The lean towards the track is an estimate.
  if(st.stop.code==='130')for(const s of [-1,1]){
    const face=(d:number)=>(s<0?0:gapAt(c,d))+s*(st.edge+.18)
    b.sweep('paint',a,z,[[s*.1,f+2.94],[s*.09,f+3.25],[s*.02,y-.05]],0x5f2b3c,1,3.2,face)
  }
  const middle=(d:number)=>gapAt(c,d)/2,top=y-.06,foot=-.46
  // The slab rests on a girder with short haunches at every post.
  b.sweep('cement',a,z,[[-.21,top],[-.21,top-.3],[.21,top-.3],[.21,top]],0x5d5b59,2,3.2,middle)
  for(let i=0;i<n;i++){
    const d=first+i*step,x=middle(d)
    b.box('cement',d,x,(foot+top)/2,.36,top-foot,.52,0xa4a2a0)
    b.box('base',d,x,foot+.24,.372,.48,.532,0x3a3938)
    b.box('cement',d,x,top-.4,.36,.22,.98,0x6a6866)
    if(sign&&i%every===Math.floor(every/2))for(const s of [-1,1]){
      b.face(sign,d,x+s*.186,f+1.72,.5,.5,s*HALF)
    }
  }
}
