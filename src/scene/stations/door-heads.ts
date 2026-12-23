/** Name strips over the platform doors of Lines 5 and 6, read off platform
 * photographs listed in docs/seoul-platform-form.md. */
export type DoorHead=Readonly<{
  /** Dark band behind white names. The casing above it is bare metal. */
  band?:number,
  /** Line colour running above the names, not along the door leaves. */
  stripe:boolean}>
// Woojangsan, the stations with doors of 2009 and later in the east, and the
// Macheon branch. Wangsimni had a white strip before its doors were renewed.
const slate=new Set(['516','536','540','541','542','543','545','546','547','548','549','550','551','552','553'])
export function doorHead(route:string,id:string):DoorHead|undefined{
  if(route==='K6'&&id!=='648')return {band:0x5d6264,stripe:false}
  if(!/^K5/.test(route))return
  if(id.startsWith('P')||slate.has(id))return {band:id.startsWith('P')||id==='548'?0x555a66:0x687183,stripe:id==='536'}
  // The extension to Hanam prints the names on plain white panels.
  return {stripe:Number(id)<554}
}

/** Glass of the platform doors on Lines 5 and 6. The leaves carry a notice at
 * eye level and another at the foot, without a bar. Only the emergency exits
 * between them have a push bar. */
export type DoorPanes=Readonly<{
  /** Edge of the glass. */
  rim:number,frame?:number,glass?:number,
  /** Push bar of the fixed panes, on each of them or on the first beside a door. */
  bar:number,every:boolean,
  /** Lit advertising frames that cover every other set of fixed panes. */
  ads:boolean}>
const lit={K5:new Set(['520','521','523','524','528','534','537','539','545','546','547']),
  K6:new Set(['617','619','622','623','625','626','630','631','634','639','641','642','645'])}
export function doorPanes(route:string,id:string):DoorPanes|undefined{
  if(route==='K6'&&id!=='648')return {rim:0x5e7674,bar:0xc9cf4a,every:true,ads:lit.K6.has(id)}
  if(!/^K5/.test(route))return
  if(Number(id)>=554)return {rim:0x2f3434,frame:0xb9bbb8,glass:0x5c6262,bar:0xc98f45,every:true,ads:false}
  const east=doorHead(route,id)?.band!==undefined
  return {rim:0x5e7674,bar:east?0xc9cf4a:0xa9cbb6,every:east,ads:lit.K5.has(id)}
}
