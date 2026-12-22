import {clamp,type Network,type Stop} from '../lines.ts'
import {boardable} from './network.ts'

type Location=Pick<Stop,'x'|'y'>
type Hit={key:string,index:number,x:number,y:number}
const colors=['','#438aff','#18c56a','#ff8c36','#34c4f1','#aa83ef','#d98243','#a4b63d','#fc578b','#d6b477']

export class MapView {
  private center={x:900,y:2850}
  private zoom=.049
  private hits:Hit[]=[]
  private key='K1'
  private index=0
  private player?:Location
  private canvas:HTMLCanvasElement
  private net:Network
  private roads:Path2D[]=[]
  constructor(canvas:HTMLCanvasElement,net:Network,pick:(key:string,i:number)=>void){
    this.canvas=canvas;this.net=net
    new ResizeObserver(()=>this.draw()).observe(canvas)
    void fetch('./data/seoul-map.json').then(r=>r.json()).then((layers:number[][][][])=>{
      this.roads=layers.map(layer=>{
        const path=new Path2D()
        for(const line of layer)line.forEach(([x,y],i)=>i?path.lineTo(x,y):path.moveTo(x,y))
        return path
      })
      this.draw()
    }).catch(()=>{})
    const pointers=new Map<number,Location>()
    let distance=0
    canvas.onpointerdown=e=>{
      if(pointers.size===2)return
      canvas.setPointerCapture(e.pointerId)
      pointers.set(e.pointerId,{x:e.offsetX,y:e.offsetY})
      distance=pointers.size===1?0:Infinity
    }
    canvas.onpointermove=e=>{
      const drag=pointers.get(e.pointerId)
      if(!drag)return
      const x=e.offsetX,y=e.offsetY,dx=x-drag.x,dy=y-drag.y
      const other=pointers.size===2?[...pointers.values()].find(p=>p!==drag):undefined
      pointers.set(e.pointerId,{x,y})
      distance+=Math.hypot(dx,dy)
      // Pan by the movement of the midpoint, then scale around its new
      // position. A two-finger gesture never picks a station on release.
      this.center.x-=dx/(pointers.size*this.zoom)
      this.center.y-=dy/(pointers.size*this.zoom)
      if(other){
        const before=Math.hypot(drag.x-other.x,drag.y-other.y)
        const after=Math.hypot(x-other.x,y-other.y)
        this.scale(after&&before?after/before:1,(x+other.x)/2,(y+other.y)/2)
      }else this.draw()
    }
    canvas.onpointercancel=canvas.onlostpointercapture=e=>{pointers.delete(e.pointerId)}
    canvas.onpointerup=e=>{
      if(pointers.delete(e.pointerId)&&distance<(e.pointerType==='touch'?10:6)){
        let best:Hit|undefined,min=e.pointerType==='touch'?23:19
        for(const hit of this.hits){
          const d=Math.hypot(hit.x-e.offsetX,hit.y-e.offsetY)
          if(d<min){min=d;best=hit}
        }
        if(best)pick(best.key,best.index)
      }
    }
    canvas.onwheel=e=>{e.preventDefault();this.scale(Math.exp(-e.deltaY*.002),e.offsetX,e.offsetY)}
  }
  scale(factor:number,x=this.canvas.clientWidth/2,y=this.canvas.clientHeight/2){
    const next=clamp(this.zoom*factor,.002,.38)
    const shift=1/this.zoom-1/next
    this.center.x+=(x-this.canvas.clientWidth/2)*shift
    this.center.y+=(y-this.canvas.clientHeight/2)*shift
    this.zoom=next;this.draw()
  }
  fit(){
    const {stops}=this.net[this.key]
    const xs=stops.map(s=>s.x),ys=stops.map(s=>s.y)
    const w=Math.max(...xs)-Math.min(...xs),h=Math.max(...ys)-Math.min(...ys)
    this.center={x:Math.min(...xs)+w/2,y:Math.min(...ys)+h/2}
    this.zoom=Math.min(.18,this.canvas.clientWidth*.8/w,this.canvas.clientHeight*.72/h)
    this.draw()
  }
  select(key:string,index:number,recenter=true,player?:Location){
    this.key=key;this.index=index;this.player=player
    if(recenter){
      const {x,y}=player??this.net[key].stops[index]
      this.center={x,y}
      this.zoom=clamp(this.zoom,.042,.092)
    }
    this.draw()
  }
  private draw(){
    const canvas=this.canvas,w=canvas.clientWidth,h=canvas.clientHeight
    if(!w||!h)return
    const ratio=Math.min(devicePixelRatio,2),z=this.zoom
    if(canvas.width!==Math.round(w*ratio)||canvas.height!==Math.round(h*ratio)){
      canvas.width=Math.round(w*ratio);canvas.height=Math.round(h*ratio)
    }
    const c=canvas.getContext('2d')!
    c.setTransform(ratio,0,0,ratio,0,0)
    c.fillStyle='#101b28';c.fillRect(0,0,w,h)
    const tx=w/2-this.center.x*z,ty=h/2-this.center.y*z
    c.save();c.translate(tx,ty);c.scale(z,z)
    c.lineJoin='round';c.lineCap='round'
    this.roads.forEach((path,i)=>{
      c.lineWidth=[.8,1.55,Math.max(2,z*68),Math.max(4,z*810)][i]/z
      c.strokeStyle=['#1b2a39','#223343','#1d405e','#1b435f'][i];c.stroke(path)
    })
    const related=(key:string)=>key.slice(0,2)===this.key.slice(0,2)
    const lines=Object.values(this.net).filter(l=>l.code!==this.key&&l.code!=='K9X')
    lines.sort((a,b)=>Number(related(a.code))-Number(related(b.code)))
    lines.push(this.net[this.key])
    for(const l of lines){
      const active=l.code===this.key
      c.beginPath()
      l.path.forEach(([x,y],i)=>i?c.lineTo(x,y):c.moveTo(x,y))
      c.strokeStyle='#0b1623';c.lineWidth=(active?9:5)/z;c.stroke()
      c.strokeStyle=(colors[+l.code[1]]??l.color)+(active?'ff':related(l.code)?'dc':'ac')
      c.lineWidth=(active?5.4:related(l.code)?3.5:2.65)/z;c.stroke()
    }
    c.restore()
    this.hits=[]
    const bounds=canvas.getBoundingClientRect()
    const controls=Array.from(canvas.parentElement?.querySelectorAll('#find,.s-zoom,.s-map a,#saved:not([hidden])')??[],el=>{
      const r=el.getBoundingClientRect()
      return [r.left-bounds.left,r.top-bounds.top,r.right-bounds.left,r.bottom-bounds.top]
    })
    const occupied=controls.slice()
    const chosen=this.net[this.key].stops[this.index]
    const pin=this.player??chosen,px=pin.x*z+tx,py=pin.y*z+ty
    occupied.push([px-13,py-13,px+13,py+13])
    const names=new Map<string,Hit[]>()
    for(const l of lines.reverse()){
      l.stops.forEach((s,index)=>{
        const x=s.x*z+tx,y=s.y*z+ty
        if(x<0||x>w||y<0||y>h||!boardable(l.code,s.name))return
        if(!related(l.code)&&z<.016&&index%5)return
        // Only merge overlapping markers. Sinchon and Yangpyeong each
        // refer to two separate stations, even at network overview scale.
        const nearby=names.get(s.name)??[]
        if(nearby.some(p=>Math.hypot(p.x-x,p.y-y)<10))return
        const hit={x,y,index,key:l.code}
        nearby.push(hit);names.set(s.name,nearby)
        this.hits.push(hit)
        if(related(l.code))occupied.push([x-6,y-6,x+6,y+6])
      })
    }
    // Place the callout away from adjacent junctions and their markers.
    const label=this.player?'열차 위치':chosen.code+'  '+chosen.name
    c.font='bold 15px sans-serif'
    const width=c.measureText(label).width+32
    let boxX=px-width/2,boxY=py-62,dx=0,dy=-1,best=Infinity
    for(const [u,v] of [[0,-1],[0,1],[1,0],[-1,0]]){
      const x=px-width/2+u*(width/2+26),y=py-18+v*44
      let score=x<0||y<0||x+width>w||y+36>h?1000:0
      if(controls.some(([a,b,u,v])=>x<u&&x+width>a&&y<v&&y+36>b))score+=500
      for(const hit of this.hits){
        if(hit.x>x-7&&hit.x<x+width+7&&hit.y>y-7&&hit.y<y+43)score+=related(hit.key)?10:1
      }
      if(score<best){best=score;boxX=x;boxY=y;dx=u;dy=v}
      if(!score)break
    }
    occupied.push([boxX,boxY,boxX+width,boxY+36])
    for(const {key,index,x,y} of this.hits){
      const l=this.net[key],active=key===this.key,branch=related(key)
      const name=l.stops[index].name
      c.beginPath();c.arc(x,y,active?4.8:branch?3.8:2.8,0,Math.PI*2)
      c.fillStyle=active?'#fff':'#172232';c.fill()
      c.strokeStyle=colors[+key[1]]??l.color;c.lineWidth=active?2.3:1.5;c.stroke()
      if(!this.player&&active&&index===this.index||z<.021&&!branch)continue
      c.font=(active?'bold 13':branch?'bold 12':'12')+'px sans-serif'
      const width=c.measureText(name).width
      const places=[[x+9,y-9],[x-9-width,y-9]]
      if(branch)places.push([x-width/2,y+9],[x-width/2,y-28])
      for(const [left,top] of places){
        if(left<2||top<0||left+width>w-2||top+19>h)continue
        if(occupied.some(([a,b,u,v])=>left<u+3&&left+width>a-3&&top<v&&top+19>b))continue
        occupied.push([left,top,left+width,top+19])
        c.lineWidth=3;c.strokeStyle='#111d29';c.strokeText(name,left,top+14)
        c.fillStyle=active?'#fff':branch?'#e3ecfa':'#b5c6d5';c.fillText(name,left,top+14)
        break
      }
    }
    c.font='bold 15px sans-serif'
    c.beginPath();c.arc(px,py,11,0,Math.PI*2);c.fillStyle=colors[+this.key[1]]??this.net[this.key].color;c.fill()
    c.strokeStyle='#fff';c.lineWidth=3;c.stroke()
    c.beginPath();c.roundRect(boxX,boxY,width,36,10);c.fillStyle='#fff';c.fill()
    c.beginPath();c.moveTo(px+27*dx-7*dy,py+27*dy+7*dx)
    c.lineTo(px+19*dx,py+19*dy);c.lineTo(px+27*dx+7*dy,py+27*dy-7*dx);c.fill()
    c.fillStyle='#142136';c.fillText(label,boxX+16,boxY+23)
  }
}
