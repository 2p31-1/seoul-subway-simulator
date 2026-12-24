import {PI,type Batch} from '../geometry.ts'

// Platforms of the Gyeongui and Jungang lines whose way up is a pair of
// escalators between two columns: Goksan (5774), Unjeong with green glass
// (20626), Cheongnyangni (42003) and Wangsimni (27995, 4238).
const pairs:Record<string,number>={K323:0x2c3135,K329:0x3f7a66,K117:0x2c3135,K116:0x4a5053}
export const escalatorPair=(line:string,code:string):number|undefined=>
  /^KcS?$/.test(line)||code==='K117'&&/^Kf/.test(line)?pairs[code]:undefined

/** Two escalators side by side in the place of the steps. `side` is the colour
 * of the balustrades. The rails are rubber. */
export function escalators(b:Batch,x:number,f:number,exit:string,roof:number,base:number,top:number,climb:number,side:number){
  const run=14.4,n=Math.ceil((top-f)/.2),pitch=run/n,at=(t:number)=>base+climb*t
  for(const k of [-1,1]){
    const q=x+k*.55
    for(let j=0;j<n;j++){
      const h=(j+1)*(top-f)/n
      // The dark body under the treads is wide enough to be read as a way out
      // (registerExits). One lane leads up and one down.
      b.box('rubber',at((j+.5)*pitch),x+k*.515,f+h-.105,1,.2,pitch+.006,0x1f2325)
      b.box('steel',at((j+.5)*pitch),q,f+h-.09,.78,.18,pitch+.006,0x33373a)
      b.box('steel',at((j+.04)*pitch),q,f+h+.002,.78,.012,.03,0x9b9f9f)
    }
    b.box('steel',at(-.75),q,f+.012,.8,.024,1.3,0x8f9494)
  }
  for(const u of [-1.02,0,1.02]){
    const wide=u?.1:.2
    b.rod('cement',b.coord(at(0),x+u,f-.1),b.coord(at(run),x+u,top-.1),.32,0x6f7274,.36)
    b.quad('rubber',b.coord(at(-.6),x+u,f+.1),b.coord(at(run),x+u,top+.1),b.coord(at(run),x+u,top+.86),b.coord(at(-.6),x+u,f+.86),side)
    b.quad('rubber',b.coord(at(run),x+u,top+.1),b.coord(at(-.6),x+u,f+.1),b.coord(at(-.6),x+u,f+.86),b.coord(at(run),x+u,top+.86),side)
    b.rod('rubber',b.coord(at(-1),x+u,f+.88),b.coord(at(run),x+u,top+.9),.045,0x141618,wide*.6)
    b.box('steel',at(-.75),x+u,f+.42,wide,.84,.62,0x8d9292)
  }
  // A slim post with a push plate guards each side of the foot.
  for(const o of [-1,1]){
    b.box('chrome',at(-1.75),x+o*1.12,f+.5,.14,1,.12,0xc6c9c9)
    b.box('steel',at(-2.1),x+o*.8,(roof+f+2.41)/2,.048,roof-f-2.41,.048,0x899393)
  }
  b.box('base',at(-2.1),x,f+2.41,2.35,.601,.174,0x162434)
  b.face(exit,at(-2.2),x,f+2.41,2.29,.55,climb===1?0:PI)
  b.box('bumps',at(-2.35),x,f+.011,1.9,.024,.6)
}
