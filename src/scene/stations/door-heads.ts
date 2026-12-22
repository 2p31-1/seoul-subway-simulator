/** Name strips over the platform doors of Lines 5 and 6, read off platform
 * photographs listed in docs/seoul-platform-form.md. */
export type DoorHead=Readonly<{
  /** Dark band behind white names. The casing above it is bare metal. */
  band?:number,
  /** Line colour running above the names, not along the door leaves. */
  stripe:boolean}>
// Woojangsan, the stations with doors of 2009 and later in the east, and the
// Macheon branch. Wangsimni had a white strip before its doors were renewed.
const slate=new Set(['516','536','538','540','541','542','543','545','546','547','548','549','550','551','552','553'])
export function doorHead(route:string,id:string):DoorHead|undefined{
  if(route==='K6'&&id!=='648')return {band:0x5d6264,stripe:false}
  if(!/^K5/.test(route))return
  if(id.startsWith('P')||slate.has(id))return {band:0x555a66,stripe:id==='536'}
  // The extension to Hanam prints the names on plain white panels.
  return {stripe:Number(id)<554}
}
