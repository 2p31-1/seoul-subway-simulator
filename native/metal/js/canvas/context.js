// CanvasRenderingContext2D which records its calls and hands them to
// CoreGraphics in one batch. The numbers are those of src/canvas/context.rs.
//
// host.canvas(id,ops,count,text)      replay commands, text joined by \u0001
// host.measure(font,text,align,base,spacing)  seven numbers of measureText()
// host.path(id,ops,count)             keep a Path2D under an id
// host.read(id,x,y,w,h) / host.write(id,bytes,x,y,w)
// host.drop(id)                       release a canvas
globalThis.__canvasKit=host=>{
const aligns={left:0,start:0,center:1,right:2,end:2}
const baselines={alphabetic:0,middle:1,top:2,bottom:3,hanging:4,ideographic:5}
const caps={butt:0,round:1,square:2},joins={miter:0,round:1,bevel:2}
let serial=0


/** Growing command list. One list per canvas, so that drawing on two
 * canvases alternately keeps the order within each. */
class Recorder{
  ops=new Float64Array(256)
  n=0
  words=[]
  index=new Map()
  push(...values){
    if(this.n+values.length>this.ops.length){
      const next=new Float64Array(Math.max(this.ops.length*2,this.n+values.length))
      next.set(this.ops);this.ops=next
    }
    for(const v of values)this.ops[this.n++]=v
  }
  word(s){
    s=String(s)
    let i=this.index.get(s)
    if(i===undefined){i=this.words.length;this.words.push(s);this.index.set(s,i)}
    return i
  }
  take(){
    const text=this.words.join('\u0001'),count=this.n
    this.n=0
    if(this.words.length){this.words=[];this.index.clear()}
    return [this.ops,count,text]
  }
}
const corners=(radii=0)=>{
  const list=(typeof radii==='number'||!radii.length&&typeof radii==='object'&&!Array.isArray(radii)?[radii]:[...radii])
    .map(r=>typeof r==='number'?[r,r]:[r.x??0,r.y??0])
  const [a,b=a,c=a,d=b]=list
  return [...a,...b,...c,...d]
}
const build={
  closePath(){this.rec.push(6)},
  moveTo(x,y){this.rec.push(7,x,y)},
  lineTo(x,y){this.rec.push(8,x,y)},
  bezierCurveTo(a,b,c,d,x,y){this.rec.push(9,a,b,c,d,x,y)},
  quadraticCurveTo(a,b,x,y){this.rec.push(10,a,b,x,y)},
  arc(x,y,r,from,to,ccw=false){this.rec.push(11,x,y,r,r,0,from,to,ccw?1:0)},
  ellipse(x,y,rx,ry,turn,from,to,ccw=false){this.rec.push(11,x,y,rx,ry,turn,from,to,ccw?1:0)},
  arcTo(a,b,c,d,r){this.rec.push(12,a,b,c,d,r)},
  rect(x,y,w,h){this.rec.push(13,x,y,w,h)},
  roundRect(x,y,w,h,radii){this.rec.push(14,x,y,w,h,...corners(radii))}
}
class Path2D{
  constructor(){this.id=++serial;this.rec=new Recorder()}
  ready(){
    if(this.rec.n){const [ops,n]=this.rec.take();host.path(this.id,ops,n)}
    return this.id
  }
}
Object.assign(Path2D.prototype,build)
class CanvasGradient{
  constructor(ends){this.ends=ends;this.stops=[];this.version=0}
  addColorStop(at,color){this.stops.push([at,color]);this.version++}
}
class CanvasPattern{constructor(image){this.image=image}setTransform(){}}

const initial=()=>({fillStyle:'#000000',strokeStyle:'#000000',lineWidth:1,lineCap:'butt',lineJoin:'miter',miterLimit:10,
  lineDashOffset:0,font:'10px sans-serif',textAlign:'start',textBaseline:'alphabetic',globalAlpha:1,
  globalCompositeOperation:'source-over',shadowColor:'rgba(0, 0, 0, 0)',shadowBlur:0,shadowOffsetX:0,shadowOffsetY:0,
  imageSmoothingEnabled:true,dash:[],matrix:[1,0,0,1,0,0]})
const sources=new WeakMap()
/** Register a native image so that it can be drawn. */
const source=image=>{
  if(image?.__context){image.__context.flush();return image.__context.id}
  if(image?.__image)return image.__image
  return sources.get(image)??0
}

class Context{
  constructor(canvas,id){
    this.canvas=canvas;this.id=id;this.rec=new Recorder()
    this.s=initial();this.stack=[]
    this.drawn=0
    // Paint objects sent last, to notice colour stops added later.
    this.sent=['#000000',0,'#000000',0]
  }
  resize(w,h){
    this.rec.take()
    this.rec.push(41,w,h)
    if(this.opaque!==undefined)this.rec.push(42,this.opaque?1:0)
    this.s=initial();this.stack=[];this.sent=['#000000',0,'#000000',0]
    this.drawn++
  }
  flush(){
    if(!this.rec.n)return
    const [ops,n,text]=this.rec.take()
    host.canvas(this.id,ops,n,text)
  }
  save(){this.stack.push({...this.s,matrix:this.s.matrix.slice(),sent:this.sent.slice()});this.rec.push(1)}
  restore(){
    const s=this.stack.pop()
    if(!s)return
    this.sent=s.sent;delete s.sent
    this.s=s;this.rec.push(2)
  }
  setTransform(a,b,c,d,e,f){
    if(typeof a==='object'&&a)({a,b,c,d,e,f}=a)
    this.s.matrix=[a??1,b??0,c??0,d??1,e??0,f??0]
    this.rec.push(3,...this.s.matrix)
  }
  resetTransform(){this.setTransform(1,0,0,1,0,0)}
  getTransform(){const [a,b,c,d,e,f]=this.s.matrix;return {a,b,c,d,e,f}}
  transform(a,b,c,d,e,f){
    const m=this.s.matrix
    this.s.matrix=[m[0]*a+m[2]*b,m[1]*a+m[3]*b,m[0]*c+m[2]*d,m[1]*c+m[3]*d,m[0]*e+m[2]*f+m[4],m[1]*e+m[3]*f+m[5]]
    this.rec.push(4,a,b,c,d,e,f)
  }
  translate(x,y){this.transform(1,0,0,1,x,y)}
  scale(x,y){this.transform(x,0,0,y,0,0)}
  rotate(t){const c=Math.cos(t),s=Math.sin(t);this.transform(c,s,-s,c,0,0)}
  beginPath(){this.rec.push(5)}
  paint(kind){
    const value=kind?this.s.strokeStyle:this.s.fillStyle,at=kind*2
    const version=value.version??0
    this.drawn++
    if(this.sent[at]===value&&this.sent[at+1]===version)return
    this.sent[at]=value;this.sent[at+1]=version
    if(typeof value==='string')this.rec.push(24+kind,this.rec.word(value))
    else if(value instanceof CanvasGradient)
      this.rec.push(26,kind,...value.ends,value.stops.length,...value.stops.flatMap(([p,c])=>[p,this.rec.word(c)]))
    else this.rec.push(27,kind,source(value.image))
  }
  route(a,b){
    const path=a instanceof Path2D?a:undefined
    return [(path?b:a)==='evenodd'?1:0,path?path.ready():-1]
  }
  fill(a,b){this.paint(0);this.rec.push(15,...this.route(a,b))}
  stroke(a){this.paint(1);this.rec.push(16,this.route(a)[1])}
  clip(a,b){this.rec.push(17,...this.route(a,b))}
  fillRect(x,y,w,h){this.paint(0);this.rec.push(18,x,y,w,h)}
  strokeRect(x,y,w,h){this.paint(1);this.rec.push(19,x,y,w,h)}
  clearRect(x,y,w,h){this.drawn++;this.rec.push(20,x,y,w,h)}
  fillText(text,x,y,max=Infinity){this.paint(0);this.rec.push(21,this.rec.word(text),x,y,max)}
  strokeText(text,x,y,max=Infinity){this.paint(1);this.rec.push(22,this.rec.word(text),x,y,max)}
  measureText(text){
    const m=host.measure(this.s.font,String(text),aligns[this.s.textAlign],baselines[this.s.textBaseline],this.s.spacing??0)
    return {width:m[0],actualBoundingBoxLeft:m[1],actualBoundingBoxRight:m[2],actualBoundingBoxAscent:m[3],
      actualBoundingBoxDescent:m[4],fontBoundingBoxAscent:m[5],fontBoundingBoxDescent:m[6]}
  }
  setLineDash(list){
    this.s.dash=list.length%2?[...list,...list]:[...list]
    this.rec.push(32,this.s.dash.length,...this.s.dash)
  }
  getLineDash(){return this.s.dash.slice()}
  createLinearGradient(a,b,c,d){return new CanvasGradient([a,b,-1,c,d,-1])}
  createRadialGradient(a,b,r,c,d,q){return new CanvasGradient([a,b,r,c,d,q])}
  createPattern(image){return new CanvasPattern(image)}
  drawImage(image,...v){
    const id=source(image)
    if(!id)return
    const w=image.naturalWidth||image.width,h=image.naturalHeight||image.height
    const [sx,sy,sw,sh,x,y,dw,dh]=v.length>=8?v:[0,0,w,h,v[0],v[1],v[2]??w,v[3]??h]
    this.drawn++
    this.rec.push(23,id,sx,sy,sw,sh,x,y,dw,dh)
  }
  createImageData(w,h){
    if(typeof w==='object')({width:w,height:h}=w)
    return {width:w,height:h,data:new Uint8ClampedArray(w*h*4),colorSpace:'srgb'}
  }
  getImageData(x,y,w,h){
    this.flush()
    return {width:w,height:h,data:new Uint8ClampedArray(host.read(this.id,x,y,w,h)),colorSpace:'srgb'}
  }
  putImageData(image,x,y){
    this.flush();this.drawn++
    host.write(this.id,new Uint8Array(image.data.buffer,image.data.byteOffset,image.data.byteLength),x,y,image.width)
  }
}
Object.assign(Context.prototype,build)
const shadow=c=>c.rec.push(39,c.s.shadowOffsetX,c.s.shadowOffsetY,c.s.shadowBlur,c.rec.word(c.s.shadowColor))
const setters={
  fillStyle:null,strokeStyle:null,
  lineWidth:(c,v)=>c.rec.push(28,v),lineCap:(c,v)=>c.rec.push(29,caps[v]),lineJoin:(c,v)=>c.rec.push(30,joins[v]),
  miterLimit:(c,v)=>c.rec.push(31,v),lineDashOffset:(c,v)=>c.rec.push(33,v),// A canvas in the page inherits the letter spacing of its element.
  font:(c,v)=>c.rec.push(34,c.rec.word(v),c.s.spacing=c.canvas.letterSpacing??0),
  textAlign:(c,v)=>c.rec.push(35,aligns[v]),textBaseline:(c,v)=>c.rec.push(36,baselines[v]),
  globalAlpha:(c,v)=>c.rec.push(37,v),globalCompositeOperation:(c,v)=>c.rec.push(38,c.rec.word(v)),
  shadowColor:shadow,shadowBlur:shadow,shadowOffsetX:shadow,shadowOffsetY:shadow,
  imageSmoothingEnabled:(c,v)=>c.rec.push(40,v?1:0)
}
for(const [name,send] of Object.entries(setters))Object.defineProperty(Context.prototype,name,{
  get(){return this.s[name]},
  set(v){
    if(this.s[name]===v||typeof v==='number'&&!Number.isFinite(v))return
    this.s[name]=v
    send?.(this,v)
  }
})
for(const name of ['direction','letterSpacing','wordSpacing','fontKerning','filter','imageSmoothingQuality','fontStretch'])
  Context.prototype[name]=undefined

return {
  Path2D,CanvasGradient,CanvasPattern,
  /** A 2D context for a canvas object with width and height. A sheet is a
   * canvas outside of the page: its text is smoothed whatever the styles. */
  create(canvas,sheet){
    const c=new Context(canvas,++serial)
    if(sheet)c.opaque=sheet.alpha===false
    c.resize(canvas.width,canvas.height)
    return c
  },
  nextId:()=>++serial,
  release:c=>host.drop(c.id)
}
}
