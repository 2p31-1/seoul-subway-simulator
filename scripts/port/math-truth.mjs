// Chrome의 Math.* 결과를 기록한다. node scripts/port/math-truth.mjs <출력 폴더> [함수마다 표본 수]
// 결과는 PORT_MATH_TRUTH=<폴더> cargo test -p seoul-math -- --ignored 로 Rust 구현과 비교한다.
import fs from 'node:fs'
import {chromium} from 'playwright'
const [dir,count='1000000']=process.argv.slice(2)
fs.mkdirSync(dir,{recursive:true})
const browser=await chromium.launch({headless:true,args:['--mute-audio'],...process.env.CHROME?{executablePath:process.env.CHROME}:{channel:'chrome'}})
console.log('Chrome',browser.version())
const page=await browser.newPage()
await page.goto('about:blank')
await page.evaluate(()=>{
  let n=20261219|0
  const r=()=>(((n=(Math.imul(n,1664525)+1013904223)|0)>>>0)+((n=(Math.imul(n,1664525)+1013904223)|0)>>>0)/4294967296)/4294967296
  const spread=(...sizes)=>i=>(r()-.5)*2*sizes[i%sizes.length]
  // 장면 코드가 실제로 넣는 간단한 수: 짧은 소수, pi의 배수, f32 값.
  const simple=(f,lo=-Infinity,hi=Infinity)=>i=>{
    let x=f(i)
    if(i%7===1)x=Math.round(x*1000)/1000
    if(i%7===2)x=Math.round(x*16)*Math.PI/16
    if(i%7===3)x=Math.fround(x)
    return x<lo||x>hi?r()*(isFinite(hi)?hi:1):x
  }
  const angle=simple(spread(.01,1,4,30,1000,1e5,1e8)),any=simple(spread(1e-4,1,10,1000,1e6)),unit=simple(spread(1,1,.01),-1,1),
    positive=i=>Math.abs(any(i))||1
  const exponents=[2.4,.41666,1/2.4,1.35,2,3,.5,-1,.25,10,1.6,.75]
  const inputs={sin:[angle],cos:[angle],tan:[angle],asin:[unit],acos:[unit],atan:[any],exp:[simple(spread(.01,1,10,100,700))],
    expm1:[simple(spread(1e-3,1,10))],log:[positive],log1p:[positive],log2:[positive],log10:[positive],cbrt:[any],asinh:[any],
    sinh:[simple(spread(1,10,100))],tanh:[simple(spread(1,10))],atan2:[any,any],
    pow:[positive,i=>i%3?exponents[i%exponents.length]:(r()-.5)*8],hypot2:[any,any],hypot3:[any,any,any],hypot4:[any,any,any,any]}
  window.sample=(name,count)=>{
    const make=inputs[name],k=make.length+1,out=new Float64Array(count*k),f=Math[name.replace(/^hypot\d$/,'hypot')]
    for(let i=0;i<count;i++){
      for(let j=0;j<k-1;j++)out[i*k+j]=make[j](i*(j+1)+j)
      out[i*k+k-1]=k===2?f(out[i*k]):k===3?f(out[i*k],out[i*k+1]):f(...out.subarray(i*k,i*k+k-1))
    }
    let text='';const bytes=new Uint8Array(out.buffer)
    for(let i=0;i<bytes.length;i+=32768)text+=String.fromCharCode(...bytes.subarray(i,i+32768))
    return btoa(text)
  }
  window.names=Object.keys(inputs)
})
for(const name of await page.evaluate(()=>window.names))
  fs.writeFileSync(dir+'/'+name+'.bin',Buffer.from(await page.evaluate(([n,c])=>window.sample(n,c),[name,+count]),'base64'))
await browser.close()
