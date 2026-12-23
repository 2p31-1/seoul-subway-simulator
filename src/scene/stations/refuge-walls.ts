import type {Batch,ProfilePoint} from '../geometry.ts'
import type {Platform} from '../../course.ts'
import {gapAt,sidingAt} from '../way.ts'

// Green acoustic walls behind the refuge track of the platforms for Munsan.
// Sinwon (4532, 20184, 34985) and Asin (957, 4530) have a tall two-tone sheet
// wall, Guksu (34984, 37965, 33550) a lower one with glass leaning in at the
// top. Heights and lengths are estimates from the photographs.
type Look={half:number,border:number,sheet:number,top:number,lean:number,low:number,high:number,glass?:number,post:number}
const looks:Readonly<Record<string,Look>>={
  K131:{half:104,border:1.5,sheet:4.3,top:4.3,lean:0,low:0x3f9d6b,high:0xa3d6a4,post:0xb7bdb9},
  K133:{half:104,border:1.5,sheet:4.3,top:4.3,lean:0,low:0x35965f,high:0x8ccf97,post:0xaab2ae},
  K132:{half:104,border:1.05,sheet:2,top:3.3,lean:.36,low:0x2f9a66,high:0x55b87c,glass:0x6fb3a6,post:0x9db1ab}
}
export function refugeWall(b:Batch,st:Platform){
  const c=b.course,look=c.line.code==='Kc'&&st.siding==='inner'?looks[st.stop.code]:undefined
  if(!look)return
  const {half,border,sheet,top,lean,low,high,glass,post}=look
  // Trains for Munsan run on the left of the plan when the course does.
  const s=c.dir<0?-1:1
  const axis=(d:number)=>(s<0?sidingAt(c,d):gapAt(c,d)-sidingAt(c,d))+s*3.7
  const a=st.d-half,z=st.d+half
  const lay=(key:string,line:ProfilePoint[],color:number)=>b.sweep(key,a,z,line,color,2,4,axis)
  lay('cement',[[-.13,-.9,.6],[-.13,.12],[.13,.12],[.13,-.9,.6]],0xaaa79d)
  lay('paint',[[0,.12],[0,border]],low)
  lay('paint',[[0,border],[0,sheet]],high)
  // Shadow lines of the folded sheets.
  for(let y=.36;y<sheet-.05;y+=.24)lay('paint',[[-s*.03,y],[-s*.03,y+.035]],y<border?0x2a7d53:0x74b583)
  if(glass!==undefined)lay('glass',[[0,sheet],[-s*lean*.3,sheet+.55],[-s*lean,top]],glass)
  lay('steel',[[-s*lean-.05,top-.04],[-s*lean-.05,top+.04],[-s*lean+.05,top+.04],[-s*lean+.05,top-.04]],post)
  if(glass!==undefined)lay('steel',[[-s*.06,sheet-.05],[-s*.06,sheet+.05]],post)
  const n=Math.round(2*half/2.6)
  for(let i=0;i<=n;i++){
    const d=a+(z-a)*i/n,x=axis(d)
    b.box('steel',d,x-s*.07,(sheet+.12)/2,.14,sheet-.12,.13,post)
    if(lean)b.rod('steel',b.coord(d,x-s*.07,sheet),b.coord(d,x-s*(lean+.05),top),.1,post)
  }
}
