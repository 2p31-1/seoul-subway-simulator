import {PI,type Batch} from '../geometry.ts'
import {canvasMap} from '../materials.ts'
import {stationFont} from '../koreanSigns.ts'

type Pen=CanvasRenderingContext2D
const box=(p:Pen,color:string,x:number,y:number,w:number,h:number)=>{p.fillStyle=color;p.fillRect(x,y,w,h)}
function sign(b:Batch,key:string,w:number,h:number,draw:(p:Pen)=>void,lit=1.05){
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(w,h,draw),lit)
  b.ownSign(key)
  return key
}
/** What is seen through the glass of an office: a lit ceiling, cupboards, and
 * frosted stripes over the lower half. */
function room(p:Pen,w:number,h:number,frost:number){
  box(p,'#aeb9b5',0,0,w,h);box(p,'#d3dad6',0,0,w,h*.24)
  for(let i=0;i<3;i++)box(p,'#f8fbfa',w*(.08+i*.33),h*.07,w*.2,h*.035)
  box(p,'#8d9a97',0,h*.24,w,h*.02);box(p,'#c5c2b6',w*.06,h*.36,w*.26,h*.64);box(p,'#8b8f8c',w*.42,h*.42,w*.2,h*.58)
  box(p,'#d9d6cb',w*.7,h*.33,w*.24,h*.67);box(p,'#3c4346',w*.46,h*.5,w*.12,h*.1)
  for(let i=0;i<9;i++)box(p,'rgba(232,240,238,.72)',0,h*(frost+i*.035),w,h*(.012+i*.002))
}

/** Safety office of the first stage beside the gates: windows over a tiled
 * sill, a glass door and an orange panel over it. Photographs 39250, 39257,
 * 39277, 39305, 39317 and 39333. Its place on the wall is estimated. */
export function nineDesk(b:Batch,right:number,y:number,gate:number){
  const view=sign(b,'Nine office window',512,320,p=>room(p,512,320,.62),.85)
  const door=sign(b,'Nine office door',384,448,p=>{
    room(p,384,448,.36)
    for(const x of [0,188,376])box(p,'#c3c8c9',x,0,8,448)
    box(p,'#d7dadb',0,0,384,10);box(p,'#d7dadb',0,430,384,18)
    for(const x of [172,206])box(p,'#eef1f1',x,190,6,110)
    box(p,'#f4f4ef',58,176,70,52);box(p,'#f4f4ef',250,190,64,38)
  },.85)
  const name=sign(b,'Nine office name',512,136,p=>{
    box(p,'#e58a2b',0,0,512,136)
    p.strokeStyle='#fff';p.lineWidth=6;p.strokeRect(26,28,72,80)
    p.fillStyle='#fff';p.textBaseline='middle';p.textAlign='center'
    p.font='700 66px '+stationFont(false,'i');p.fillText('i',62,70)
    p.textAlign='left';p.font='700 56px '+stationFont(false,'안전관리실');p.fillText('안전관리실',124,54,270)
    p.font='500 27px '+stationFont(false,'Safety');p.fillText('Safety Control Room',124,104,270)
  })
  const x=right-.035,from=gate+.55,sill=.98,head=2.4,wide=2.3,way=1.72,to=from+wide+way
  b.face(view,from+wide/2,x,y+(sill+head)/2,wide,head-sill,-PI/2)
  b.face(door,from+wide+way/2,x,y+1.09,way,2.14,-PI/2)
  b.face(name,from+wide+way/2,x-.03,y+2.42,way,way*136/512,-PI/2)
  // Steel posts and rails, and a stone foot under the sill.
  for(const d of [from,from+wide*.36,from+wide*.72,from+wide,to])b.box('steel',d,x,y+(d>=from+wide-.01?1.33:(sill+head)/2),.05,d>=from+wide-.01?2.66:head-sill,.06,0xc6cbcc)
  for(const h of [sill,head])b.box('steel',from+wide/2,x,y+h,.055,.05,wide,0xc6cbcc)
  b.box('steel',from+wide+way/2,x,y+2.17,.05,.04,way,0xc6cbcc)
  b.box('granite',from+wide/2,right-.012,y+.32,.024,.38,wide,0xa9a8a4)
}

/** Seonyudo has dark reeds on the wall behind the gates: photograph 32383. */
export function nineMural(b:Batch,id:string,x:number,y:number,a:number){
  if(id!=='912')return
  const reeds=sign(b,'Seonyudo reeds',1024,320,p=>{
    box(p,'#b9bdb4',0,0,1024,320)
    for(let i=0;i<260;i++){
      const u=(i*137.5)%1024,h=90+(i*53)%190,lean=((i*29)%90)-30
      p.strokeStyle=['#2f352f','#4a5148','#6b7266'][i%3];p.lineWidth=1.5+(i%4)
      p.beginPath();p.moveTo(u,320);p.quadraticCurveTo(u+lean*.3,320-h*.6,u+lean,320-h);p.stroke()
    }
  },.95)
  b.box('steel',a+.02,x,y+1.6,6.5,2.06,.04,0x8f9492);b.face(reeds,a+.045,x,y+1.6,6.4,2,PI)
}
