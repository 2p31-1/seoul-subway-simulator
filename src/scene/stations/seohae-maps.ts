import {HALF,type Batch} from '../geometry.ts'
import {canvasMap} from '../materials.ts'

// Lit wall panel with three maps under a dark head, photographed on the
// platforms of Sosaeul (955), Seonbu (3350, 6166) and Siu (390). The maps here
// are drawn with made-up streets. Sizes are read off the wall panels.
const key='Seohae wall maps',w=4.5,h=1.95,head=.42

function sheet(p:CanvasRenderingContext2D,x:number,y:number,u:number,v:number,seed:number){
  let n=seed
  const next=()=>(n=(n*16807)%2147483647)/2147483647
  p.save();p.beginPath();p.rect(x,y,u,v);p.clip()
  p.fillStyle=['#dfe8c8','#eef1ee','#dcecd6'][seed%3];p.fillRect(x,y,u,v)
  for(let i=0;i<26;i++){
    p.fillStyle=['#c5dba6','#f1ead2','#bcd9ea','#d3e6bd'][i%4]
    p.beginPath();p.ellipse(x+next()*u,y+next()*v,14+next()*46,9+next()*30,next()*3,0,7);p.fill()
  }
  p.lineCap='round'
  for(let i=0;i<30;i++){
    p.strokeStyle=i%7===0?'#e9a44a':'#ffffff';p.lineWidth=i%7===0?5:2.5
    const a=x+next()*u,b=y+next()*v,t=next()*3.2,r=60+next()*240
    p.beginPath();p.moveTo(a-Math.cos(t)*r,b-Math.sin(t)*r)
    p.quadraticCurveTo(a+next()*30,b+next()*30,a+Math.cos(t)*r,b+Math.sin(t)*r);p.stroke()
  }
  p.strokeStyle='#7fb53b';p.lineWidth=6;p.beginPath();p.moveTo(x+u*.2,y+v);p.bezierCurveTo(x+u*.3,y+v*.6,x+u*.7,y+v*.5,x+u*.6,y);p.stroke()
  p.fillStyle='#d8362c';p.beginPath();p.arc(x+u*.48,y+v*.54,8,0,7);p.fill()
  p.restore()
}

/** `t` is the distance along the track, `face` the wall and `s` the side it looks to. */
export function wallMaps(b:Batch,t:number,face:number,s:number,f:number){
  if(!b.kit.has(key))b.kit.sign(key,canvasMap(1024,444,(p,u,v)=>{
    p.fillStyle='#2b3036';p.fillRect(0,0,u,v)
    const top=v*head/h
    p.strokeStyle='#e8ebec';p.lineWidth=3;p.beginPath();p.arc(u/2,top/2,16,0,7);p.stroke()
    p.fillStyle='#e8ebec';p.textAlign='center';p.textBaseline='middle';p.font='700 22px Seoul,sans-serif';p.fillText('i',u/2,top/2+1)
    for(let i=0;i<3;i++)sheet(p,8+i*(u/3),top,u/3-14,v-top-8,i+1)
  }),1.05)
  b.ownSign(key)
  b.box('rubber',t,face+s*.03,f+1.62,.06,h+.06,w+.06,0x25292e)
  b.face(key,t,face+s*.066,f+1.62,w,h,s*HALF)
}
