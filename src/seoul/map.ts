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
    void fetch('/data/seoul-map.json').then(r=>r.json()).then((layers:number[][][][])=>{
      this.roads=layers.map(layer=>{
        const path=new Path2D()
        for(const line of layer)line.forEach(([x,y],i)=>i?path.lineTo(x,y):path.moveTo(x,y))
        return path
      })
      this.draw()
    }).catch(()=>{})
    let drag:Location|undefined,distance=0
    canvas.onpointerdown=e=>{
      canvas.setPointerCapture(e.pointerId)
      drag={x:e.clientX,y:e.clientY};distance=0
    }
    canvas.onpointermove=e=>{
      if(!drag)return
      const dx=e.clientX-drag.x,dy=e.clientY-drag.y
      this.center.x-=dx/this.zoom;this.center.y-=dy/this.zoom
      distance+=Math.hypot(dx,dy);drag={x:e.clientX,y:e.clientY}
      this.draw()
    }
    canvas.onpointercancel=()=>{drag=undefined}
    canvas.onpointerup=e=>{
      if(drag&&distance<6){
        let best:Hit|undefined,min=19
        for(const hit of this.hits){
          const d=Math.hypot(hit.x-e.offsetX,hit.y-e.offsetY)
          if(d<min){min=d;best=hit}
        }
        if(best)pick(best.key,best.index)
      }
      drag=undefined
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
    const lines=Object.values(this.net).filter(l=>l.code!==this.key&&l.code!=='K9X')
    lines.push(this.net[this.key])
    for(const l of lines){
      const active=l.code===this.key
      c.beginPath()
      l.path.forEach(([x,y],i)=>i?c.lineTo(x,y):c.moveTo(x,y))
      c.strokeStyle='#0b1623';c.lineWidth=(active?9:5)/z;c.stroke()
      c.strokeStyle=(colors[+l.code[1]]??l.color)+(active?'ff':'ac')
      c.lineWidth=(active?5.4:2.65)/z;c.stroke()
    }
    c.restore()
    this.hits=[]
    const occupied:number[][]=[]
    const chosen=this.net[this.key].stops[this.index]
    const pin=this.player??chosen,px=pin.x*z+tx,py=pin.y*z+ty
    occupied.push([px-76,py-65,px+76,py+13])
    const names=new Set<string>()
    for(const l of lines.reverse()){
      const active=l.code===this.key
      l.stops.forEach((s,index)=>{
        const x=s.x*z+tx,y=s.y*z+ty
        if(x<0||x>w||y<0||y>h||!boardable(l.code,s.name))return
        this.hits.push({x,y,index,key:l.code})
        if(names.has(s.name))return
        names.add(s.name)
        if(!active&&z<.016&&index%5)return
        c.beginPath();c.arc(x,y,active?4.8:2.8,0,Math.PI*2)
        c.fillStyle=active?'#fff':'#172232';c.fill()
        c.strokeStyle=(colors[+l.code[1]]??l.color);c.lineWidth=active?2.3:1.5;c.stroke()
        if(!this.player&&s.name===chosen.name||z<.021&&!active)return
        c.font=(active?'bold 13':'12')+'px sans-serif'
        const width=c.measureText(s.name).width
        const left=x+9,top=y-9
        if(occupied.some(([a,b,u,v])=>left<u+3&&left+width>a-3&&top<v&&top+19>b))return
        occupied.push([left,top,left+width,top+19])
        c.lineWidth=3;c.strokeStyle='#111d29';c.strokeText(s.name,left,y+5)
        c.fillStyle=active?'#fff':'#b5c6d5';c.fillText(s.name,left,y+5)
      })
    }
    const label=this.player?'열차 위치':chosen.code+'  '+chosen.name
    c.font='bold 15px sans-serif'
    const width=c.measureText(label).width+32
    c.beginPath();c.arc(px,py,11,0,Math.PI*2);c.fillStyle=colors[+this.key[1]]??this.net[this.key].color;c.fill()
    c.strokeStyle='#fff';c.lineWidth=3;c.stroke()
    c.beginPath();c.roundRect(px-width/2,py-62,width,36,10);c.fillStyle='#fff';c.fill()
    c.beginPath();c.moveTo(px-7,py-27);c.lineTo(px,py-19);c.lineTo(px+7,py-27);c.fill()
    c.fillStyle='#142136';c.fillText(label,px-width/2+16,py-39)
  }
}
