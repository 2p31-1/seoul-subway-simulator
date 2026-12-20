// How the lists of a web page move under a finger on an iPhone. Chrome moves
// them in another way than Safari, so the measure is a WKWebView in the
// simulator: fixed paths of a finger go in, and every touch and every offset of
// the list come out.
//   node scripts/scroll-probe.mjs <folder> <simulator> [name,name...]
//   node scripts/scroll-probe.mjs <folder> --pack name,name... > src/ui/native/core/pan.json
// Leaves <name>.txt for each path in <folder>, with the offsets of the list
// ("at") and the place and opacity of its scroll bar ("bar"). More rules for the
// page come from PROBE_STYLE, and PROBE_STICKY=1 adds rows which stay at both
// ends for pictures. The second command keeps some of
// them for the tests of src/ui/native/core/pan.rs: how far the list can go,
// the finger as [ms, phase, y] and the list as [ms, offset].
import {execFileSync} from 'node:child_process'
import {cpSync,mkdirSync,readFileSync,writeFileSync} from 'node:fs'
import {dirname,join,resolve} from 'node:path'
import {fileURLToPath} from 'node:url'

const [folder,device,only]=process.argv.slice(2)
if(!device){console.error('scroll-probe.mjs <폴더> <시뮬레이터 UDID> [이름,이름...]');process.exit(2)}
if(device==='--pack'){
  const packed=only.split(',').map(name=>{
    const lines=readFileSync(join(folder,name+'.txt'),'utf8').trim().split('\n').map(l=>l.split(' '))
    const kind=k=>lines.filter(l=>l[0]===k).map(l=>l.slice(1).map(Number)),touches=kind('touch'),start=touches[0][0]
    const ms=t=>+(t-start).toFixed(1),[,,,tall,,content]=lines.find(l=>l[0]==='list')
    const at=kind('at'),before=at.filter(a=>a[0]<start).at(-1)
    return `${JSON.stringify(name)}:${JSON.stringify({range:content-tall,start:before[1],finger:touches.map(([t,p,,y])=>[ms(t),p,+y.toFixed(2)]),list:at.filter(a=>a[0]>=start).map(([t,y])=>[ms(t),+y.toFixed(2)])})}`
  })
  console.log(`{\n${packed.join(',\n')}\n}`)
  process.exit()
}
const out=resolve(folder),made=join(out,'project')
mkdirSync(out,{recursive:true})

/** A finger: places and milliseconds. The simulator fills in what lies between,
 * 60 times in a second, and hurries through stops which are closer. */
const finger=(...stops)=>stops.map(p=>p.map(v=>+v.toFixed(3)).join(' ')).join(',')
/** Up by `way` points at `speed` points in a second, from `t`. */
const flick=(way,speed,t=0,y=420)=>finger([200,y,t],[200,y,t+20],[200,y-way,t+20+Math.abs(way)/speed*1000])
const all={
  slow:[60,500,finger([200,450,0],[200,450,100],[200,250,2100],[200,250,2600])],
  down:[60,500,finger([200,250,0],[200,250,100],[200,450,1100],[200,450,1600])],
  ...Object.fromEntries([200,400,800,1600,3200,6000].map(v=>['flick'+v,[200,500,flick(Math.min(200,v/4),v)]])),
  back:[200,5000,flick(-200,1600,0,220)],
  ...Object.fromEntries([20,40,70,100,200].map(ms=>['rest'+ms,[200,500,finger([200,450,0],[200,450,20],[200,250,145],[200,250,145+ms])]])),
  slowing:[200,500,finger([200,480,0],[200,480,20],[200,330,120],[200,300,220])],
  turning:[200,500,finger([200,300,0],[200,300,20],[200,450,170],[200,350,270])],
  ...Object.fromEntries([[120,300,60],[60,60,150],[200,80,20],[40,90,200],[150,20,90],[30,160,70],[90,90,90,10],[20,60,140,220]].map((ways,i)=>{
    let y=520,t=20
    return ['free'+i,[200,500,finger([200,y,0],[200,y,t],...ways.map(w=>[200,y-=w,t+=60]))]]
  })),
  top:[60,0,finger([200,200,0],[200,200,20],[200,400,1020],[200,400,1520])],
  far:[60,0,finger([200,160,0],[200,160,20],[200,540,1020],[200,540,1520])],
  foot:[60,2600,finger([200,500,0],[200,500,20],[200,200,820],[200,200,2500])],
  thrown:[60,0,flick(-200,1600,0,220)],
  end:[60,2300,flick(200,1600)],
  hard:[60,2300,flick(200,5000)],
  grab:[60,0,finger([200,200,0],[200,200,20],[200,400,520],[200,400,700])+'/'+finger([200,300,820],[200,300,1400],[200,340,1800],[200,340,2200])],
  short:[6,0,finger([200,400,0],[200,400,20],[200,250,520],[200,250,900])],
  twice:[200,500,flick(150,1500)+'/'+flick(150,1500,400)],
  thrice:[200,500,[0,350,700,1050].map(t=>flick(150,1500,t)).join('/')],
  against:[200,3000,flick(150,1500)+'/'+flick(-150,1500,400,250)],
  ...Object.fromEntries([2,4,5,6].map(n=>['times'+n,[400,500,Array.from({length:n},(_,i)=>flick(150,1500,i*450)).join('/')]])),
  ...Object.fromEntries([[800,450],[3000,450],[1500,800],[1500,1300],[1500,2000]].map(([v,gap])=>[`three${v}-${gap}`,[400,500,[0,1,2].map(i=>flick(150,v,i*gap)).join('/')]])),
  ...Object.fromEntries([[9,1500,450],[6,1500,900],[6,600,450],[6,1500,1700],[6,3000,450]].map(([n,v,gap])=>[`many${n}-${v}-${gap}`,[1500,500,Array.from({length:n},(_,i)=>flick(150,v,i*gap)).join('/')]])),
  mixed:[400,500,[flick(150,1500),flick(150,600,450),flick(150,1500,1000)].join('/')],
  ...Object.fromEntries([220,260,300,340].map(v=>['least'+v,[200,500,finger([200,450,0],[200,450,20],[200,450-v/2,520],[200,450-v/2-1,521])]])),
  tiny:[200,500,finger([200,400,0],[200,380,30])],
  inward:[60,0,finger([200,200,0],[200,200,20],[200,420,420],[200,340,500])],
  ...Object.fromEntries([60,90,110,150].map(n=>['angle'+n,[200,500,finger([100,480,0],[100,480,20],[200,480-n,420],[200,480-n,600])]])),
  ...Object.fromEntries([6,9,11,14,20,40].map(n=>['side'+n,[6,0,finger([100,325,0],[100,325,50],[100+n,325,250],[100+n,325,400])]])),
  ...Object.fromEntries([300,700,1100,1500].map(t=>['stop'+t,[200,500,flick(150,600)+'/'+finger([200,300,400+t],[200,300,460+t])]])),
  catch:[200,500,flick(150,1500)+'/'+finger([200,300,500],[200,300,900])],
  touch:[200,500,flick(150,1500)+'/'+finger([200,300,500],[200,300,560])],
  late:[200,500,flick(150,400)+'/'+finger([200,300,1600],[200,300,1660])],
  ...Object.fromEntries([4,8,9,10,11,12,16].map(n=>['move'+n,[60,500,finger([200,400,0],[200,400,50],[200,400-n,250],[200,400-n,400])]])),
  flat:[60,500,finger([100,400,0],[100,400,20],[300,400,420],[300,400,600])],
  wide:[60,500,finger([100,400,0],[100,400,20],[220,340,420],[220,340,600])],
  bent:[60,500,finger([100,400,0],[100,400,20],[200,400,320],[200,250,720],[200,250,900])],
  outside:[60,500,finger([200,300,0],[200,300,20],[200,60,820],[200,60,1200])]
}
const names=only?.split(',')??Object.keys(all)
writeFileSync(join(out,'list.txt'),names.map(n=>`${n} ${all[n].join(' ')}`).join('\n')+'\n')
cpSync(join(dirname(fileURLToPath(import.meta.url)),'scroll-probe'),made,{recursive:true})
const run=(...a)=>execFileSync(a[0],a.slice(1),{cwd:made,stdio:'inherit',env:{...process.env,TEST_RUNNER_PROBE_LIST:join(out,'list.txt'),TEST_RUNNER_PROBE_FOLDER:out,TEST_RUNNER_PROBE_STYLE:process.env.PROBE_STYLE??'',TEST_RUNNER_PROBE_STICKY:process.env.PROBE_STICKY??''}})
run('xcodegen','generate','--quiet')
run('xcodebuild','-quiet','-project','ScrollProbe.xcodeproj','-scheme','ScrollProbe','-destination','id='+device,'-derivedDataPath',join(made,'build'),'test')
