import {Vector3} from 'three'
import type {Platform} from '../../course.ts'
import {HALF,random,type Batch} from '../geometry.ts'
import {canvasMap} from '../materials.ts'

// Prints on the glass of the full-height screens. None of these lines has a
// bar across the panes: emergency panes and sliding leaves carry strips,
// notices and warnings instead. Heights are read off the doors, 2.3 m high.
// Incheon 1: a red strip and yellow ovals on the emergency panes, blue
// priority strips on the leaves (#29104, #980, #18531, #4294); green ovals
// and strips at the stations of 2009 and 2025 (#4303, #975).
// Incheon 2: a green strip and a round lock in a broad black stile, an
// orange-red strip on the leaves (#23130, #20479, #1977).
// Seohae: rows of white dots over a red strip, a pale strip and a yellow
// notice at the foot of the leaves (#19295, #513, #390, #6166).
type Look='old'|'green'|'two'|'seohae'
export const screenLook=(route:string,st:Platform):Look|undefined=>
  route==='Kb'?'two':route==='Ka'?st.stop.code>'I132'||st.stop.code<'I110'?'green':'old':
    route==='Ki'&&!st.outside&&st.stop.code>='S13'?'seohae':undefined
/** Paint of the frames and of the sill under the panes. */
export const screenFrame:Record<Look,[number,number]>={
  old:[0xa3abb2,0x9ba2a7],green:[0xaab0b4,0xa3a8aa],two:[0x9b9fa3,0xc6c7c3],seohae:[0xa9b2ba,0xa9b2ba]}
/** Pale silver of the head, on which the names are printed directly
 * (#955, #513, #516, #5570). Line 2 has a white head of its own. */
export const screenHead:Partial<Record<Look,number>>={old:0xdde4ea,green:0xe4e6e6,seohae:0xe6e9ea}

type Ctx=CanvasRenderingContext2D
const W=512,H=720,low=.195,tall=2.02
// Picture row of a height over the platform.
const row=(h:number)=>(low+tall-h)/tall*H
const strip=(p:Ctx,h:number,deep:number,from:number,to:number,color:string)=>{
  p.fillStyle=color;p.fillRect(from,row(h+deep/2),to-from,deep/tall*H)
}
const words=(p:Ctx,text:string,x:number,h:number,size:number,color:string,width:number,align:CanvasTextAlign='center')=>{
  p.fillStyle=color;p.textAlign=align;p.textBaseline='middle'
  p.font='700 '+size+'px Seoul,sans-serif';p.fillText(text,x,row(h),width)
}
const ring=(p:Ctx,x:number,h:number,r:number,fill:string,edge:string)=>{
  p.fillStyle=fill;p.strokeStyle=edge;p.lineWidth=r*.24
  p.beginPath();p.arc(x,row(h),r,0,Math.PI*2);p.fill();p.stroke()
}
const triangle=(p:Ctx,x:number,h:number,r:number,color:string,mark:string)=>{
  const y=row(h);p.fillStyle=color;p.beginPath()
  p.moveTo(x,y-r);p.lineTo(x+r*1.1,y+r*.85);p.lineTo(x-r*1.1,y+r*.85);p.fill()
  p.fillStyle=mark;p.fillRect(x-r*.1,y-r*.4,r*.2,r*.65);p.fillRect(x-r*.1,y+r*.42,r*.2,r*.2)
}
const notice=(p:Ctx,x:number,h:number,w:number,k:number,top:string,sheet:string)=>{
  const y=row(h);p.fillStyle=sheet;p.fillRect(x-w/2,y-k/2,w,k)
  p.fillStyle=top;p.fillRect(x-w/2,y-k/2,w,k*.27)
  p.fillStyle='#6b6b66';for(let i=0;i<4;i++)p.fillRect(x-w*.38,y-k*.12+i*k*.14,w*(i===3?.5:.76),2.5)
}
const dots=(p:Ctx,h:number,rows:number,from:number,to:number,color:string,r=4,gap=13)=>{
  p.fillStyle=color
  for(let j=0;j<rows;j++)for(let x=from;x<=to;x+=gap){
    p.beginPath();p.arc(x,row(h)+(j-(rows-1)/2)*gap,r,0,Math.PI*2);p.fill()
  }
}

/** One emergency pane. `inner` is the side of the stile shared by the pair. */
function pane(p:Ctx,look:Look,inner:'left'|'right'|'none',extra:boolean){
  const at=(u:number)=>inner==='left'?W-u:u,span=(u:number,v:number):[number,number]=>at(u)<at(v)?[at(u),at(v)]:[at(v),at(u)]
  if(look==='two'){
    if(inner!=='none'){
      const [a,b]=span(W-86,W);p.fillStyle='#141517';p.fillRect(a,0,b-a,H)
      ring(p,at(W-44),1.04,19,'#b9bcbc','#7f8384')
      notice(p,at(W-128),1.1,56,82,'#e9d32a','#eeeeea')
    }
    const [a,b]=span(24,inner==='none'?W-24:W-100)
    strip(p,.9,.072,a,b,'#63bd45');strip(p,.9,.072,a+(b-a)*.3,a+(b-a)*.78,'#e9b43a')
    words(p,'비상시 사용하는 문',a+(b-a)*.54,.9,20,'#2a2a28',(b-a)*.44)
    if(extra){
      // Network map over the upper half of the pane.
      const [c,d]=span(8,inner==='none'?W-8:W-92),y=row(2.18),k=row(1.3)-y
      p.fillStyle='#f2f3f1';p.fillRect(c,y,d-c,k);p.fillStyle='#26282b';p.fillRect(c,y,d-c,k*.09)
      p.fillStyle='#e4e6e4';p.fillRect(c+(d-c)*.03,y+k*.035,(d-c)*.3,k*.03)
      // Thin lines that turn by eighths, with stops along them (23130).
      const colors=['#1d4f9c','#3ba547','#e8782a','#4aa3cf','#8b4f99','#c0851f','#6b7a2a','#d3557e','#1f9a8a','#b0302f','#77a8d8','#4c5a8a','#c9a227','#5aa9a0']
      const rng=random(23130),X=(d-c)/26,Y=k*.86/17
      p.lineWidth=1.8
      for(const [i,color] of colors.entries()){
        let u=1+Math.floor(rng()*3),v=1+(i*5+2)%15
        const g=(m:number,n:number):[number,number]=>[c+X*m,y+k*.12+Y*n]
        const stops:[number,number][]=[g(u,v)];p.strokeStyle=color;p.beginPath();p.moveTo(...g(u,v))
        while(u<24){
          const run=2+Math.floor(rng()*4),turn=(v<4?1:v>12?-1:rng()<.5?-1:1)*(rng()<.62?1:0)
          for(let n=0;n<run&&u<25&&(!turn||v+turn>0&&v+turn<16);n++){u++;v+=turn;stops.push(g(u,v))}
          if(turn&&(v<=1||v>=15)){u++;stops.push(g(u,v))}
          p.lineTo(...g(u,v))
        }
        p.stroke();p.fillStyle='#fdfdfb'
        for(const [m,n] of stops){p.beginPath();p.arc(m,n,2.2,0,Math.PI*2);p.fill();p.lineWidth=1;p.stroke();p.lineWidth=1.8}
      }
    }
    return
  }
  if(look==='seohae'){
    dots(p,1.3,6,64,W-64,'#dfe4e2',4,14)
    strip(p,1.08,.074,44,W-44,'#b9303a')
    words(p,'비상문   EMERGENCY EXIT DOOR   非常門',W/2,1.08,19,'#f4eeee',W-130)
    notice(p,at(W-60),1.72,54,84,'#c93a40','#e7ecd9')
    if(extra){
      const a=W*.2,w=W*.52,y=row(1.98),k=row(1.52)-y
      p.fillStyle='#f3f5f0';p.fillRect(a,y,w,k);p.fillStyle='#8cc63f';p.fillRect(a,y,w*.36,k*.2)
      p.fillRect(a+w*.08,y+k*.58,w*.84,5)
      p.fillStyle='#55585a';for(let i=0;i<12;i++)p.fillRect(a+w*(.09+.074*i),y+k*(i%2?.66:.38),4,k*.16)
      ring(p,a+w*.34,1.86,13,'#c8323c','#ffffff')
    }
    return
  }
  const red=look==='old'
  strip(p,.93,.06,30,W-30,red?'#b5373a':'#2f8f4d')
  words(p,'비상시 문을 여세요',W/2,.93,20,red?'#f3c53c':'#bfe6b0',W*.5)
  notice(p,at(W-62),1.72,60,92,'#e6c440','#efead2')
  if(!extra)return
  p.fillStyle=red?'#f2cf24':'#8fd02c';p.strokeStyle=red?'#c8302e':'#3f8f2c';p.lineWidth=12
  p.beginPath();p.ellipse(W/2,row(1.42),108,44,0,0,Math.PI*2);p.fill();p.stroke()
  words(p,'비상문',W/2,1.44,48,red?'#1f1f1d':'#1f3a16',170);words(p,'Emergency Door',W/2,1.35,15,red?'#1f1f1d':'#1f3a16',120)
}

/** One sliding leaf. `right` is the leaf on the reader's right. */
function leaf(p:Ctx,look:Look,right:boolean,plate:boolean){
  const at=(u:number)=>right?u:W-u
  const arrow=(x:number,h:number,r:number,ink:string)=>{
    ring(p,x,h,r,'rgba(0,0,0,0)',ink)
    const k=right?1:-1,y=row(h);p.fillStyle=ink;p.beginPath()
    p.moveTo(x+k*r*.5,y);p.lineTo(x-k*r*.32,y-r*.5);p.lineTo(x-k*r*.32,y+r*.5);p.fill()
  }
  if(look==='two'){
    strip(p,1.09,.125,26,W-26,'#dd672b');arrow(at(66),1.09,17,'#2a2422')
    if(right)for(let i=0;i<3;i++)ring(p,W-66-i*42,1.09,15,'#efe4dc','#a83232')
    triangle(p,72,.36,22,'#c9d22e','#1c1d1a')
    words(p,right?'Please, Mind the gap':'발빠짐 주의',106,.36,38,'#c9d22e',W-160,'left')
    return
  }
  if(look==='seohae'){
    strip(p,1.24,.095,26,W-26,'#b4c2c0')
    if(right){
      for(let i=0;i<3;i++)ring(p,86+i*46,1.24,15,'#e9ecea','#b9363c')
      p.fillStyle='#ffffff';for(let i=0;i<4;i++)p.fillRect(230,row(1.275)+i*8,W-262,3.5)
    }else{
      dots(p,1.24,3,40,W*.4,'#23282a',4,12);words(p,'타는 곳',W*.6,1.24,28,'#23282a',110)
    }
    arrow(right?46:W-62,1.24,15,'#23282a')
    strip(p,.36,.17,34,W-34,'#f0c223');triangle(p,76,.36,26,'#1f1f1d','#f0c223')
    words(p,right?'무리한 승하차 금지':'발빠짐 주의',114,.395,36,'#b3282c',W-170,'left')
    words(p,right?'사고와 열차 지연의 원인이 됩니다':'열차와 승강장 사이가 넓습니다',114,.325,23,'#1f1f1d',W-170,'left')
    return
  }
  strip(p,.93,.1,24,W-24,'#23479b')
  for(const x of [56,W-56]){
    ring(p,x,.93,16,'#f1f3f6','#f1f3f6');p.fillStyle='#23479b'
    p.beginPath();p.arc(x,row(.93)-7,4,0,Math.PI*2);p.fill();p.fillRect(x-4,row(.93)-3,8,12)
  }
  words(p,right?'교통약자를 배려해 주세요':'유모차를 먼저 태워주세요',W/2,.93,26,'#f1f3f6',W-170)
  notice(p,at(W-70),1.55,58,84,'#e6b83a','#f0ead6')
  if(plate){
    // A solid yellow warning right under the strip (#5569, #5629).
    strip(p,.72,.29,30,W-30,'#f3c81c');triangle(p,104,.72,40,'#1f1f1d','#f3c81c')
    words(p,'발빠짐 주의',164,.77,56,'#b3282c',300,'left');words(p,'Please, Mind the gap',166,.655,28,'#1f1f1d',290,'left')
    return
  }
  triangle(p,W*.3,.4,22,'#e8a033','#1f1f1d')
  words(p,'발빠짐 주의',W*.3+36,.4,38,'#e8a033',230,'left');words(p,'Please, Mind the gap',W*.3+36,.33,17,'#e8a033',220,'left')
}

// Solid yellow warnings (#5629, #5569).
const plated=new Set(['I114','I115'])
/** Marks for the panes and leaves of one edge. `x` lies on the glass and `s`
 * leads to the platform. */
export function glassMarks(b:Batch,look:Look,st:Platform,d:number,x:number,s:number,f:number){
  // Does chainage grow towards the right of somebody facing the doors?
  const o=b.coord(d,x,0),view=b.coord(d,x-s,0).sub(o),along=b.coord(d+1,x,0).sub(o)
  const forward=along.dot(new Vector3(-view.z,0,view.x))>0
  const print=(to:Batch,name:string,draw:(p:Ctx)=>void,at:number,q:number,l:number)=>{
    const key='Incheon screen '+look+' '+name
    if(!b.kit.has(key)){
      b.kit.sign(key,canvasMap(W,H,draw),.8)
      b.kit.material(key).alphaTest=.48
    }
    to.ownSign(key)
    // One sheet on the platform side. Two would show side by side through the
    // glass; the driver sees the back of this one, as in life.
    to.face(key,at,q+s*.018,f+low+tall/2,l,tall,s*HALF)
  }
  return {
    pane(at:number,q:number,l:number,j:number,count:number,extra:boolean){
      if(l<.6)return
      // One pane in a long run of doors carries the map.
      if(look==='two')extra=extra&&j===Math.min(1,count-1)&&Math.abs(Math.round((at-st.d)/5))%4===2
      const inner=count%2?'none':(j%2===0)===forward?'right':'left'
      print(b,'pane '+inner+(extra?' print':''),p=>pane(p,look,inner,extra),at,q,l)
    },
    leaf(to:Batch,at:number,q:number,l:number,o:number){
      const right=o>0===forward,plate=plated.has(st.stop.code)&&look==='old'
      print(to,(plate?'plated ':'')+(right?'leaf right':'leaf left'),p=>leaf(p,look,right,plate),at,q,l)
    }
  }
}
