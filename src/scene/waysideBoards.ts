import {canvasMap} from './materials.ts'
import {PI,type Batch} from './geometry.ts'
import type {Marker,Signal} from './waysidePlan.ts'

// Faces sit just in front of opaque pressed-metal backs. Transparent
// corners allow discs and ovals to keep their outline at long range.
type Ctx=CanvasRenderingContext2D
const black='#111214',white='#f4f5ec'
function board(b:Batch,id:string,aspect:number,paint:(ctx:Ctx,w:number,h:number)=>void){
  const key='kr-way-'+id
  if(!b.kit.has(key)){
    const texture=canvasMap(Math.round(256*Math.min(1,aspect)),Math.round(256*Math.min(1,1/aspect)),paint)
    b.kit.sign(key,texture,.78)
    b.kit.material(key).alphaTest=.48
  }
  b.ownSign(key)
  return key
}
// One greyscale lens shared by every aspect. Its mipmaps average the
// emitters into a solid disc at normal driving distances.
export function lens(b:Batch){
  return board(b,'lens',1,(p,w,h)=>{
    const shade=p.createRadialGradient(w/2,h/2,0,w/2,h/2,w/2)
    shade.addColorStop(0,'#dedede')
    shade.addColorStop(.83,'#bcbcbc')
    shade.addColorStop(1,'#777')
    p.fillStyle=shade;p.fillRect(0,0,w,h)
    p.fillStyle='#fff'
    for(let row=-10;row<=10;row++)for(let col=-9;col<=9;col++){
      p.beginPath()
      p.arc(w/2+col*14+(row%2)*7,h/2+row*12,5.4,0,2*PI)
      p.fill()
    }
  })
}
function title(p:Ctx,t:string,x:number,y:number,size:number,w:number,col=black){
  p.fillStyle=col;p.textAlign='center';p.textBaseline='middle'
  p.font='bold '+size+'px Arial,"Korail","Apple SD Gothic Neo",sans-serif'
  p.fillText(t,x,y+size*.032,w)
}
function oval(p:Ctx,w:number,h:number,edge:string,bg:string){
  p.fillStyle=bg;p.strokeStyle=edge;p.lineWidth=7
  p.beginPath();p.ellipse(w*.5,h*.5,w*.5-4,h*.5-4,0,0,2*PI);p.fill();p.stroke()
}
export function identifier(b:Batch,h:Signal,x:number,y:number){
  const circuit=h.role==='circuit',round=h.role==='block'
  const text=round||circuit?String(h.id):h.role==='departure'?'출':h.role==='home'?'장':'진로'
  const shape=circuit?'oval':round?'disc':'plate'
  const width=circuit?.415:round?.305:.327,height=circuit?.278:round?.305:.244
  const key=board(b,shape+text,width/height,(p,w,h)=>{
    if(round||circuit)oval(p,w,h,circuit?white:black,circuit?black:white)
    else{p.fillStyle=black;p.fillRect(0,0,w,h);p.strokeStyle=white;p.lineWidth=7;p.strokeRect(5,5,w-10,h-10)}
    title(p,text,w/2,h/2,h*.76,w*.73,round?black:white)
  })
  const dir=h.reverse?-1:1
  if(circuit||round){
    b.rod('base',b.coord(h.d-dir*.106,x,y),b.coord(h.d-dir*.146,x,y),height*.49,0x383d3f)
  }else b.box('paint',h.d-dir*.126,x,y,width,height,.042,0x393d42)
  b.face(key,h.d-dir*.152,x,y,width,height,h.reverse?PI:0)
}
function image(b:Batch,m:Marker){
  switch(m.kind){
    case 'grade':return board(b,'grade-'+m.gradient+'-'+m.length,4/3,(p,w,h)=>{
      p.fillStyle=white;p.fillRect(0,0,w,h)
      p.lineWidth=4;p.strokeStyle=black;p.strokeRect(2,2,w-4,h-4)
      p.fillStyle=black;p.fillRect(0,121,w,4)
      title(p,String(Math.abs(m.gradient)),87,63,107,150)
      title(p,'L = '+m.length,w/2,157,53,232)
      p.translate(205,55);p.rotate(m.gradient>0?-.59:.59)
      p.fill(new Path2D('M-35 -10H9V-21L38 0L9 21V10H-35Z'))
    })
    case 'metres':{
      const km=String(Math.floor(m.hundreds/10)),part=m.hundreds%10
      const cells=km.length+(part?1:0)
      return board(b,'km-'+m.hundreds,1/cells,(p,w,h)=>{
        p.fillStyle='#14265c';p.fillRect(0,0,w,h)
        if(part){p.fillStyle='#ffcb04';p.fillRect(0,0,w,w);title(p,String(part),w*.5,w*.5,w*.98,w*.88)}
        for(let j=0;j<km.length;j++)title(p,km[j],w*.5,w*(j+.5+(part?1:0)),w*.98,w*.88,white)
      })
    }
    case 'speed':return board(b,'speed-'+m.limit,1,(p,w,h)=>{
      oval(p,w,h,black,'#ecaf28')
      p.fillStyle=white;p.beginPath();p.arc(w*.5,h*.5,91,0,2*PI);p.fill()
      title(p,String(m.limit),w*.5,h*.5,109,153)
    })
    // SR 도시철도 시스템 일반, figure 8-22. The radius alone occupies
    // the blue face. The maintenance side shows cant and gauge widening.
    case 'curve':return board(b,'curve-'+m.radius,1.57,(p,w,h)=>{
      p.fillStyle='#50b3df';p.fillRect(0,0,w,h)
      p.strokeStyle='#315769';p.lineWidth=3;p.strokeRect(1,1,w-2,h-2)
      title(p,String(m.radius),w/2,h/2,h*1.02,w*.87,'#fff')
    })
    case 'transition':return board(b,'control-'+m.to,1.8,(p,w,h)=>{
      p.fillStyle='#efd630';p.fillRect(0,0,w,h)
      p.lineWidth=6;p.strokeStyle=black;p.strokeRect(5,5,w-10,h-10)
      title(p,m.to.toUpperCase(),w/2,h/2,89,213)
    })
    case 'power':return board(b,'power-'+m.action+'-'+m.to,1,(p,w,h)=>{
      if(m.action==='warning'){
        // Korean Railway Society KSR2015A288, 가선절연구간 예고표지.
        oval(p,w,h,black,'#ffac1c')
        p.clip()
        p.translate(w/2,h/2);p.rotate(-PI/4)
        p.fillStyle=black
        for(const x of [-66,26])p.fillRect(x,-h/2,40,h)
      }else{
        const coast=m.action==='coast'
        p.fillStyle=coast?'#ffc32a':white;p.fillRect(0,0,w,h)
        p.strokeStyle=black;p.lineWidth=8;p.strokeRect(7,7,w-14,h-14)
        title(p,coast?'타행':'역행',w/2,h*.31,90,w*.84)
        title(p,m.to,w/2,h*.73,91,w*.84)
      }
    })
  }
}
export function marker(b:Batch,m:Marker,x:number){
  const d=m.post??m.d,tube=b.course.tunnel(d)
  const [width,height]=m.kind==='metres'?[.215,.215*(String(Math.floor(m.hundreds/10)).length+(m.hundreds%10?1:0))]:
    m.kind==='grade'?[.592,.444]:m.kind==='curve'?[.66,.42]:m.kind==='speed'?[.547,.547]:m.kind==='power'?[.64,.64]:[.68,.378]
  const scale=tube?.77:1,w=width*scale,h=height*scale
  const y=tube?1.62:m.kind==='speed'||m.kind==='power'?1.82:m.kind==='metres'?1.56:1.31
  const sign=image(b,m)
  b.box('cement',d,x,-.216,.244,.446,.246,0x999892)
  if(m.kind==='curve'){
    b.pole('steel',d,x,(y-h/2)*.5,.036,y-h/2+.012,0xacafb2)
    b.box('steel',d,x,y,w+.008,h+.008,.045,0x727b80)
    const side=m.exit?-1:1
    b.face(sign,d-side*.026,x,y,w,h,m.exit?PI:0)
    if(m.cant!==undefined){
      // Gauge is constant in the simulator, so slack is zero.
      const data=board(b,'cant-'+m.cant,w/h,(p,w,h)=>{
        p.fillStyle=white;p.fillRect(0,0,w,h)
        p.fillStyle=black;p.fillRect(0,h/2-2,w,4)
        title(p,'C = '+m.cant,w/2,h*.25,h*.42,w*.9)
        title(p,'S = 0',w/2,h*.75,h*.42,w*.9)
      })
      b.face(data,d+side*.026,x,y,w,h,m.exit?0:PI)
    }
    return
  }
  b.pole('steel',d,x,y*.5,.036,y+.084,0xacafb2)
  if(m.kind==='speed'||m.kind==='power'&&m.action==='warning')b.rod('steel',b.coord(d-.012,x,y),b.coord(d-.062,x,y),w*.495,0x82888b)
  else b.box('base',d-.033,x,y,w+.01,h+.01,.053,0x666d72)
  b.face(sign,d-.069,x,y,w,h,0)
  if(!tube)for(const o of [-1,1])b.box('steel',d+.018,x,y+o*h*.29,w*.78,.028,.044,0x777f81)
}
