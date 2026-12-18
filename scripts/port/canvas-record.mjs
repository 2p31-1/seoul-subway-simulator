// 캔버스에 쌓인 명령을 비교용 JSON 값으로 바꾼다. 다른 캔버스를 그린 명령은 그 캔버스의 명령까지 담는다.
/** {width,height,opaque,ops,canvases}. ops의 {canvas:n}은 canvases[n]이다. used에는 그림에 쓰인 캔버스가 더해진다. */
export function record(canvas,used=new Set()){
  const canvases=[],ids=new Map()
  const encode=v=>{
    if(v===null||typeof v!=='object')return Object.is(v,undefined)?null:v
    if(Array.isArray(v))return v.map(encode)
    if(v.pixels)return {pixels:{width:v.pixels.width,height:v.pixels.height,data:Array.from(v.pixels.data)}}
    if(v.getContext){
      used.add(v)
      if(!ids.has(v)){
        const entry={};ids.set(v,canvases.push(entry)-1);Object.assign(entry,body(v))
      }
      return {canvas:ids.get(v)}
    }
    if('src' in v)return {image:0}
    if(ArrayBuffer.isView(v))return [...v]
    return v
  }
  const body=c=>({width:c.width,height:c.height,opaque:c.recorder?.options?.alpha===false,ops:(c.recorder?.log??[]).map(encode)})
  return {...body(canvas),canvases}
}
