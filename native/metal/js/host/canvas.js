// 2D 캔버스 대역. 그리기 명령을 모아 장면 묶음에 싣는다.
// 브라우저에서는 진짜 컨텍스트에도 같은 명령을 실행해 화소를 얻는다.
let serial=0
const methods=['save','restore','scale','rotate','translate','transform','setTransform','resetTransform','beginPath','closePath',
  'moveTo','lineTo','bezierCurveTo','quadraticCurveTo','arc','arcTo','ellipse','rect','roundRect','fill','stroke','clip',
  'fillRect','strokeRect','clearRect','fillText','strokeText','drawImage','putImageData','setLineDash']
const pathMethods=['addPath','closePath','moveTo','lineTo','bezierCurveTo','quadraticCurveTo','arc','arcTo','ellipse','rect','roundRect']
const properties={fillStyle:'#000000',strokeStyle:'#000000',lineWidth:1,lineCap:'butt',lineJoin:'miter',miterLimit:10,lineDashOffset:0,
  font:'10px sans-serif',textAlign:'start',textBaseline:'alphabetic',direction:'inherit',letterSpacing:'0px',globalAlpha:1,
  globalCompositeOperation:'source-over',shadowBlur:0,shadowColor:'rgba(0, 0, 0, 0)',shadowOffsetX:0,shadowOffsetY:0,
  imageSmoothingEnabled:true,imageSmoothingQuality:'low',filter:'none',fontKerning:'auto'}

class Gradient{
  constructor(kind,args,real){this.id=++serial;this.kind=kind;this.args=args;this.stops=[];this.real=real}
  addColorStop(at,color){this.stops.push([at,color]);this.real?.addColorStop(at,color)}
}
class Pattern{
  constructor(source,repeat,real){this.id=++serial;this.source=source;this.repeat=repeat;this.real=real}
  setTransform(m){this.matrix=m&&[m.a,m.b,m.c,m.d,m.e,m.f];this.real?.setTransform(m)}
}
export function pathClass(Real){
  return class Path2D{
    constructor(source){
      this.id=++serial
      this.ops=typeof source==='string'?[['svg',source]]:source?source.ops.slice():[]
      if(Real)this.real=source===undefined?new Real():new Real(source.real??source)
    }
    static{
      for(const name of pathMethods)this.prototype[name]=function(...args){
        this.ops.push(name==='addPath'?['addPath',args[0].ops.slice(),...args.slice(1).map(m=>[m.a,m.b,m.c,m.d,m.e,m.f])]:[name,...args])
        this.real?.[name](...args.map(a=>a?.real??a))
      }
    }
  }
}

// 앱에 든 글꼴과 macOS·iOS에 늘 있는 글꼴. 비교 도구가 plainFonts를 켜면 나머지 이름을 빼서
// 서울남산체나 코레일체를 설치하지 않은 기기의 화면을 만든다.
const common=/^(inter variable|barlow condensed|apple sd gothic neo|applemyungjo|arial|helvetica|helvetica neue|times|courier|(ui-)?sans-serif|serif|monospace)$/i
const plain=font=>{
  const [,head,list]=/^(.*?px(?:\/\S+)?)\s+(.*)$/.exec(font)??[]
  if(!list)return font
  const kept=list.split(',').map(f=>f.trim()).filter(f=>common.test(f.replace(/["']/g,'')))
  return head+' '+(kept.join(',')||'plain')
}
/** 명령을 모으는 컨텍스트. native는 {measure(font,text,align,baseline,spacing),read(canvas,x,y,w,h)}를 줄 수 있다. */
export class Recorder{
  constructor(canvas,real,native,options){
    this.canvas=canvas;this.real=real;this.native=native;this.options=options
    this.reset()
  }
  reset(){
    // ops는 아직 보내지 않은 명령, log는 지금 모습을 처음부터 만드는 명령이다.
    this.ops=[];this.log=[];this.cleared=true;this.known=new Map()
    this.state={...properties};this.stack=[];this.matrix=[1,0,0,1,0,0];this.clipped=false;this.dash=[]
  }
  put(op){if(!this.replaying)this.ops.push(op);this.log.push(op)}
  /** 앞선 그림이 더는 보이지 않을 때 이력을 줄인다. first는 남길 그림이다. */
  forget(first=[]){
    this.log=first;this.known=new Map();this.replaying=true
    const now={state:this.state,matrix:this.matrix,dash:this.dash}
    const levels=[...this.stack,now]
    levels.forEach((level,i)=>{
      for(const name in level.state)this.put(['='+name,this.value(level.state[name])])
      this.put(['setTransform',...level.matrix]);this.put(['setLineDash',level.dash])
      if(i<levels.length-1)this.put(['save'])
    })
    this.replaying=false
  }
  // 캔버스 전체를 불투명하게 덮거나 지우는가.
  covers(name,[x,y,w,h]){
    if(this.clipped||this.stack.some(l=>l.clipped))return false
    if(name==='fillRect'){
      const {fillStyle:f,globalAlpha:a,globalCompositeOperation:c}=this.state
      if(a!==1||c!=='source-over'||typeof f!=='string'||!/^#([0-9a-f]{3}|[0-9a-f]{6})$|^(white|black)$/i.test(f))return false
    }else if(name!=='clearRect')return false
    const [a,b,c,d,e,f]=this.matrix
    if(b||c)return false
    const l=Math.min(a*x+e,a*(x+w)+e),r=Math.max(a*x+e,a*(x+w)+e),t=Math.min(d*y+f,d*(y+h)+f),u=Math.max(d*y+f,d*(y+h)+f)
    return l<=0&&t<=0&&r>=this.canvas.width&&u>=this.canvas.height
  }
  turn(name,args){
    const m=this.matrix,times=n=>[m[0]*n[0]+m[2]*n[1],m[1]*n[0]+m[3]*n[1],m[0]*n[2]+m[2]*n[3],m[1]*n[2]+m[3]*n[3],
      m[0]*n[4]+m[2]*n[5]+m[4],m[1]*n[4]+m[3]*n[5]+m[5]]
    const flat=typeof args[0]==='object'&&args[0]?['a','b','c','d','e','f'].map(k=>args[0][k]):args
    if(name==='scale')this.matrix=times([args[0],0,0,args[1],0,0])
    if(name==='translate')this.matrix=times([1,0,0,1,args[0],args[1]])
    if(name==='rotate'){const c=Math.cos(args[0]),s=Math.sin(args[0]);this.matrix=times([c,s,-s,c,0,0])}
    if(name==='transform')this.matrix=times(flat)
    if(name==='setTransform')this.matrix=flat.length?[...flat]:[1,0,0,1,0,0]
    if(name==='resetTransform')this.matrix=[1,0,0,1,0,0]
    if(name==='clip')this.clipped=true
  }
  value(v){
    if(v instanceof Gradient){
      // 색 정지점은 나중에 더해질 수 있다. 늘어난 만큼만 덧붙인다.
      if(!this.known.has(v)){this.put(['#gradient',v.id,v.kind,...v.args]);this.known.set(v,0)}
      for(let i=this.known.get(v);i<v.stops.length;i++)this.put(['#stop',v.id,...v.stops[i]])
      this.known.set(v,v.stops.length)
      return {gradient:v.id}
    }
    if(v instanceof Pattern){
      const key=JSON.stringify(v.matrix??null)
      if(this.known.get(v)!==key){
        if(!this.known.has(v))this.put(['#pattern',v.id,v.source,v.repeat])
        if(v.matrix)this.put(['#matrix',v.id,v.matrix])
        this.known.set(v,key)
      }
      return {pattern:v.id}
    }
    if(Array.isArray(v?.ops)&&v.id&&!v.getContext){
      if(this.known.get(v)!==v.ops.length){this.put(['#path',v.id,v.ops.slice()]);this.known.set(v,v.ops.length)}
      return {path:v.id}
    }
    if(v?.data&&v.width)return {pixels:{width:v.width,height:v.height,data:v.data.slice()}}
    return v
  }
  measureText(text){
    text=String(text)
    if(this.real)return this.real.measureText(text)
    const known=this.native?.measure?.(this.state.font,text,this.state.textAlign,this.state.textBaseline,parseFloat(this.state.letterSpacing)||0)
    if(known)return known
    const size=+(/([\d.]+)px/.exec(this.state.font)?.[1]??16)
    let width=0
    for(const c of text)width+=size*(c.charCodeAt(0)>0x2e7f?.92:.55)
    return {width,actualBoundingBoxAscent:size*.75,actualBoundingBoxDescent:size*.2,actualBoundingBoxLeft:0,actualBoundingBoxRight:width,
      fontBoundingBoxAscent:size*.9,fontBoundingBoxDescent:size*.25}
  }
  createImageData(w,h){
    if(typeof w==='object'){h=w.height;w=w.width}
    return this.real?.createImageData(w,h)??{width:w,height:h,data:new Uint8ClampedArray(w*h*4)}
  }
  getImageData(x,y,w,h){
    if(this.real)return this.real.getImageData(x,y,w,h)
    const data=this.native?.read?.(this.canvas,x,y,w,h)
    return {width:w,height:h,data:data??new Uint8ClampedArray(w*h*4)}
  }
  createPattern(source,repeat){return new Pattern(source,repeat,this.real?.createPattern(source.real??source,repeat))}
  getLineDash(){return this.dash??[]}
  getContextAttributes(){return this.options??{}}
  static{
    for(const [name,kind] of [['createLinearGradient','linear'],['createRadialGradient','radial'],['createConicGradient','conic']])
      this.prototype[name]=function(...args){return new Gradient(kind,args,this.real?.[name](...args))}
    for(const name of methods)this.prototype[name]=function(...args){
      if(name==='save')this.stack.push({state:{...this.state},matrix:this.matrix,dash:this.dash,clipped:this.clipped})
      if(name==='restore'&&this.stack.length)Object.assign(this,this.stack.pop())
      if(name==='setLineDash')this.dash=[...args[0]]
      this.turn(name,args)
      if(this.covers(name,args))this.forget()
      const list=args.map(a=>a instanceof Object&&typeof a.a==='number'?[a.a,a.b,a.c,a.d,a.e,a.f]:this.value(a))
      this.put([name,...list])
      // 일부씩 계속 고치는 화면은 이력이 끝없이 늘어난다. 읽을 수 있으면 화소 한 장으로 바꾼다.
      if(this.log.length>30000&&this.native?.read&&!this.clipped&&!this.stack.length){
        const {width,height}=this.canvas
        this.forget([['putImageData',{pixels:{width,height,data:this.native.read(this.canvas,0,0,width,height)}},0,0]])
      }
      this.real?.[name](...args.map(a=>a?.real??a))
    }
    for(const name in properties)Object.defineProperty(this.prototype,name,{
      get(){return this.state[name]},
      set(v){
        if(name==='font'&&globalThis.plainFonts)v=plain(v)
        if(this.state[name]===v&&typeof v!=='object')return
        this.state[name]=v
        const encoded=this.value(v)
        this.put(['='+name,encoded])
        if(this.real)this.real[name]=v?.real??v
      }
    })
  }
}

/** 화소가 없는 캔버스에 지금까지 쌓인 명령. 다른 캔버스를 그린 명령은 그 캔버스의 명령까지 담는다.
 * 묶음에 이미 실려 나간 명령은 남아 있지 않으므로 그림을 만드는 동안에만 읽을 수 있다. */
function drawing(canvas){
  const list=[],ids=new Map()
  const visit=c=>{
    if(!ids.has(c)){
      const r=c.recorder,entry={width:c.width,height:c.height,opaque:r?.options?.alpha===false}
      ids.set(c,list.push(entry)-1)
      entry.ops=r?encode(r.log):[]
    }
    // 자기 자신을 그리는 캔버스는 끝없이 되풀이되므로 다루지 않는다.
    return list[ids.get(c)].ops?ids.get(c):-1
  }
  const encode=v=>{
    if(v===null||typeof v!=='object')return v
    if(Array.isArray(v))return v.map(encode)
    if(v.pixels)return {pixels:{width:v.pixels.width,height:v.pixels.height,data:Array.from(v.pixels.data)}}
    if(v.getContext)return {canvas:visit(v)}
    if('src' in v)return {image:0}
    if(ArrayBuffer.isView(v))return [...v]
    return v
  }
  visit(canvas)
  return JSON.stringify(list)
}
/** 앱의 2D 캔버스로 화소를 읽는 함수. paint(명령,x,y,w,h)는 RGBA8 ArrayBuffer를 돌려준다. */
export const reader=paint=>(canvas,x,y,w,h)=>new Uint8ClampedArray(paint(drawing(canvas),x,y,w,h))

const aligns={left:0,start:0,center:1,right:2,end:2},baselines={alphabetic:0,middle:1,top:2,bottom:3,hanging:4,ideographic:5}
/** 앱이 재생할 때와 같은 글꼴로 폭을 잰다. 잴 수 없으면 null이다. */
export const ruler=measure=>(font,text,align,baseline,spacing)=>{
  const m=measure(font,text,aligns[align],baselines[baseline],spacing)
  return m&&{width:m[0],actualBoundingBoxLeft:m[1],actualBoundingBoxRight:m[2],actualBoundingBoxAscent:m[3],
    actualBoundingBoxDescent:m[4],fontBoundingBoxAscent:m[5],fontBoundingBoxDescent:m[6]}
}

/** document.createElement('canvas')의 대역. real이 있으면 진짜 캔버스를 그대로 돌려주고 컨텍스트만 감싼다. */
export function makeCanvas(real,native){
  if(real){
    const original=real.getContext.bind(real)
    let recorder
    real.getContext=(kind,options)=>{
      if(kind!=='2d')return original(kind,options)
      return recorder??=real.recorder=new Recorder(real,original('2d',{...options,willReadFrequently:true}),native,options)
    }
    const proto=Object.getPrototypeOf(real)
    for(const side of ['width','height']){
      const d=Object.getOwnPropertyDescriptor(proto,side)
      Object.defineProperty(real,side,{get(){return d.get.call(real)},set(v){d.set.call(real,v);recorder?.reset()}})
    }
    return real
  }
  let width=300,height=150
  return {
    style:{},dataset:{},isCanvas:true,
    get width(){return width},set width(v){width=Math.floor(v);this.recorder?.reset()},
    get height(){return height},set height(v){height=Math.floor(v);this.recorder?.reset()},
    getContext(kind,options){return kind==='2d'?this.recorder??=new Recorder(this,undefined,native,options):null},
    addEventListener(){},removeEventListener(){},setAttribute(){},remove(){}
  }
}
