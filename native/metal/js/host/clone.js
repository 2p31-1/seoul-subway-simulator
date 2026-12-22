/** `structuredClone`이 없는 JavaScriptCore용. 운행 되감기가 복사하는 수, 글자, 목록, 단순한 객체만 받는다. */
export function clone(v){
  if(typeof v==='function'||typeof v==='symbol')throw TypeError('복사할 수 없는 값')
  if(v===null||typeof v!=='object')return v
  if(Array.isArray(v))return v.map(clone)
  if(![Object.prototype,null].includes(Object.getPrototypeOf(v)))throw TypeError('복사할 수 없는 객체')
  return Object.fromEntries(Object.entries(v).map(([k,x])=>[k,clone(x)]))
}
