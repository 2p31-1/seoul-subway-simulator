// canvas-pixels.mjs가 Chrome에서 실행하는 쪽. 진짜 캔버스를 그리면서 명령도 함께 남긴다.
import {makeCanvas,pathClass,Recorder} from '../../native/metal/js/host/canvas.js'

const made=[],create=document.createElement.bind(document)
const canvas=()=>{const c=makeCanvas(create('canvas'));made.push(c);return c}
document.createElement=(name,...rest)=>name.toLowerCase()==='canvas'?canvas():create(name,...rest)
globalThis.Path2D=pathClass(globalThis.Path2D)

// 기록기는 화소를 읽기 쉬운 CPU 캔버스를 청한다. 게임은 그렇게 청하지 않아 GPU가
// 그리며, 둘은 도형의 가장자리와 162px 이상의 글자가 다르다.
const real=HTMLCanvasElement.prototype.getContext
let cpu=false
HTMLCanvasElement.prototype.getContext=function(kind,options){
  return real.call(this,kind,!cpu&&options?{...options,willReadFrequently:false}:options)
}
const rulers=new Map(),measure=Recorder.prototype.measureText
const metrics=['width','actualBoundingBoxLeft','actualBoundingBoxRight','actualBoundingBoxAscent','actualBoundingBoxDescent',
  'fontBoundingBoxAscent','fontBoundingBoxDescent']
Recorder.prototype.measureText=function(text){
  const m=measure.call(this,text),{font,textAlign,textBaseline,letterSpacing}=this.state
  const key=[font,String(text),textAlign,textBaseline,parseFloat(letterSpacing)||0]
  rulers.set(JSON.stringify(key),[...key,metrics.map(k=>m[k])])
  return m
}

export function start(cases){
  window.pixels=async({name,every,from,only,...rest})=>{
    cpu=rest.cpu
    globalThis.plainFonts=rest.plain
    // 게임은 글꼴을 다 읽은 뒤에 장면을 만든다. 이 기계에 없는 글꼴은 게임에서도 빠진다.
    await Promise.all([...document.fonts].map(f=>f.load().catch(()=>{})))
    let files=0,count=0,seen=0,out,parts,size
    const reset=()=>{out={image:[],texture:[]};parts=[];size=0}
    reset()
    const array=data=>{
      const bytes=new Uint8Array(data.buffer.slice(data.byteOffset,data.byteOffset+data.byteLength)),at=size
      parts.push(bytes);size+=bytes.length
      const pad=-size&15;if(pad){parts.push(new Uint8Array(pad));size+=pad}
      return {at,bytes:bytes.length}
    }
    // 그리기 함수는 기다리지 않으므로 지금까지 모은 것을 먼저 떼어 낸다.
    const flush=async()=>{
      if(!out.image.length)return
      const json=new TextEncoder().encode(JSON.stringify({...out,rulers:[...rulers.values()]})),head=new Uint8Array(16),body=parts
      head.set([83,67,78,49]);const v=new DataView(head.buffer);v.setUint32(4,json.length,true);v.setUint32(8,size,true)
      const file='/'+name+'-'+files+++'.scn'
      rulers.clear();reset()
      const r=await fetch(file,{method:'POST',body:new Blob([head,json,new Uint8Array(-json.length&15),...body])})
      if(!r.ok)throw Error('저장 실패 '+r.status)
    }
    let serial=1
    const pack=(c,ids)=>{
      if(ids.has(c))return ids.get(c)
      const id=serial++;ids.set(c,id)
      const r=c.recorder
      const encode=v=>{
        if(v===null||typeof v!=='object')return v
        if(Array.isArray(v))return v.map(encode)
        if(v.pixels)return {pixels:{width:v.pixels.width,height:v.pixels.height,data:array(v.pixels.data)}}
        if(v.getContext)return {canvas:pack(v,ids)}
        if('src' in v){
          const image=serial++
          out.image.push({id:image,kind:'file',path:decodeURIComponent(new URL(v.src,location.href).pathname.slice(1))})
          return {image}
        }
        if(ArrayBuffer.isView(v))return [...v]
        return v
      }
      const ops=(r?.log??[]).map(encode)
      out.image.push({id,kind:'canvas',width:c.width,height:c.height,opaque:r?.options?.alpha===false,reset:true,ops,
        pixels:r&&c.width&&c.height?array(r.real.getImageData(0,0,c.width,c.height).data):null})
      return id
    }
    const pending=[]
    const keep=(label,c)=>{
      if(only&&!label.includes(only))return
      if(seen++%every!==from)return
      const id=pack(c,new Map());out.texture.push({image:id,name:label});count++
      if(size>1e8)pending.push(flush())
    }
    await cases({
      draw(label,width,height,paint){
        if(only&&!label.includes(only))return
        if(seen%every!==from){seen++;return}
        const c=canvas();made.pop();c.width=width;c.height=height;paint(c.getContext('2d'),width,height);keep(label,c)
      },
      capture(label,run){
        const first=made.length,value=run()
        made.slice(first).forEach((c,i)=>keep(label+'.'+i,c))
        return value
      },
      give(){}
    })
    await flush();await Promise.all(pending)
    return {drawings:count,files,fonts:[...document.fonts].filter(f=>f.status==='loaded').map(f=>f.family+' '+f.weight).length}
  }
}
