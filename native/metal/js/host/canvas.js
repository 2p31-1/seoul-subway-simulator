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

/** 명령을 모으는 컨텍스트. native는 {measure(font,text),read(canvas,x,y,w,h)}를 줄 수 있다. */
export class Recorder{
  constructor(canvas,real,native,options){
    this.canvas=canvas;this.real=real;this.native=native;this.options=options
    this.reset()
  }
  reset(){
    this.ops=[];this.cleared=true;this.known=new Map()
    this.state={...properties};this.stack=[]
  }
  value(v){
    if(v instanceof Gradient){
      // 색 정지점은 나중에 더해질 수 있다. 늘어난 만큼만 덧붙인다.
      if(!this.known.has(v)){this.ops.push(['#gradient',v.id,v.kind,...v.args]);this.known.set(v,0)}
      for(let i=this.known.get(v);i<v.stops.length;i++)this.ops.push(['#stop',v.id,...v.stops[i]])
      this.known.set(v,v.stops.length)
      return {gradient:v.id}
    }
    if(v instanceof Pattern){
      const key=JSON.stringify(v.matrix??null)
      if(this.known.get(v)!==key){
        if(!this.known.has(v))this.ops.push(['#pattern',v.id,v.source,v.repeat])
        if(v.matrix)this.ops.push(['#matrix',v.id,v.matrix])
        this.known.set(v,key)
      }
      return {pattern:v.id}
    }
    if(Array.isArray(v?.ops)&&v.id&&!v.getContext){
      if(this.known.get(v)!==v.ops.length){this.ops.push(['#path',v.id,v.ops.slice()]);this.known.set(v,v.ops.length)}
      return {path:v.id}
    }
    if(v?.data&&v.width)return {pixels:{width:v.width,height:v.height,data:v.data.slice()}}
    return v
  }
  measureText(text){
    text=String(text)
    if(this.real)return this.real.measureText(text)
    if(this.native?.measure)return this.native.measure(this.state.font,text)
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
      if(name==='save')this.stack.push({...this.state})
      if(name==='restore'&&this.stack.length)this.state=this.stack.pop()
      if(name==='setLineDash')this.dash=args[0]
      const list=args.map(a=>a instanceof Object&&typeof a.a==='number'?[a.a,a.b,a.c,a.d,a.e,a.f]:this.value(a))
      this.ops.push([name,...list])
      this.real?.[name](...args.map(a=>a?.real??a))
    }
    for(const name in properties)Object.defineProperty(this.prototype,name,{
      get(){return this.state[name]},
      set(v){
        if(this.state[name]===v&&typeof v!=='object')return
        this.state[name]=v
        const encoded=this.value(v)
        this.ops.push(['='+name,encoded])
        if(this.real)this.real[name]=v?.real??v
      }
    })
  }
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
