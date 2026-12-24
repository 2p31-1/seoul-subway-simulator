// Run with the Vite server listening. Render the same meshes used in the game.
import {chromium} from 'playwright'
import {mkdir,writeFile} from 'node:fs/promises'
import assert from 'node:assert/strict'
const inspect=process.argv.includes('--inspect')
const dest=inspect?(process.env.CAPTURE_DIR||'outputs/seoul/fleet'):'native/assets/art/seoul'
await mkdir(dest,{recursive:true})
const browser=await chromium.launch({executablePath:process.env.CHROME,args:['--enable-unsafe-swiftshader']})
try {
  const page=await browser.newPage()
  const errors=[]
  page.on('console',m=>{if(m.type()==='error')errors.push(m.text().slice(0,400))})
  page.on('pageerror',e=>errors.push(e.message))
  await page.routeWebSocket(/.*/,()=>{})
  await page.route('**/model-preview.html',route=>route.fulfill({contentType:'text/html',body:'<html lang="ko"><link rel="icon" href="data:,"></html>'}))
  await page.goto('http://127.0.0.1:'+Number(process.env.PORT||5287)+'/model-preview.html')
  const selected=process.argv.slice(2).filter(s=>s!=='--inspect')
  const choices=[...'123456789abcdefghijklmnop',
    '2S','2D','9X','eX','311047','5111','312014','1G-1','1G-311047','1G-5111','1G-312014']
  for(const code of selected)assert.ok(choices.includes(code),'Unknown preview '+code)
  await page.exposeFunction('saveModel',async (name,data)=>{
    await writeFile(dest+'/'+name+'.webp',Buffer.from(data.split(',')[1],'base64'))
  })
  await page.evaluate(async ({choices,inspect})=>{
    document.documentElement.lang='ko'
    const T=await import('/node_modules/three/build/three.module.js')
    const {makeTrain}=await import('/src/train/index.ts')
    const {seoulNetwork}=await import('/src/seoul/network.ts')
    const network=seoulNetwork(await (await fetch('/data/seoul.json')).json())
    const renderer=new T.WebGLRenderer({alpha:true,antialias:true})
    renderer.setSize(1100,430)
    const scene=new T.Scene(),camera=new T.PerspectiveCamera(27,1100/430,.1,160)
    camera.position.set(7,3.1,-18.4)
    camera.lookAt(0,1.93,-5.5)
    scene.add(new T.HemisphereLight(0xeaf6ff,0xa2acc2,2.03))
    const key=new T.DirectionalLight(0xfff8eb,2.9)
    key.position.set(4,7,-6);scene.add(key)
    const frame=async name=>{
      renderer.render(scene,camera)
      const data=renderer.domElement.toDataURL('image/webp',.94)
      await window.saveModel(name,data)
      return data
    }
    for(const i of choices){
      const shuttle=i.startsWith('1G-')
      const vehicle=shuttle?i.slice(3):i.length>2?i:undefined
      const code=shuttle?'K1G':vehicle?'K1':'K'+i,line=network[code]??network[code.slice(0,2)]
      const train=makeTrain(code,line.stops.at(-1).name,'',line.stops,{vehicle})
      train.cars.forEach((car,j)=>{car.position.z=train.length*j;scene.add(car)})
      if(inspect){
        // Same lens, front datum and lamp exposure at both ends, including
        // single-car trains. Do not rotate the rear coach a second time.
        const h=train.length/2,end=(train.cars.length-1)*train.length
        scene.background=new T.Color(0xc0cfde)
        renderer.setSize(760,620)
        camera.aspect=760/620
        camera.updateProjectionMatrix()
        for(const sign of [-1,1]){
          const z=sign<0?-h:end+h
          camera.position.set(0,2.13,z+sign*10.4)
          camera.lookAt(0,2.13,z)
          key.position.z=6*sign
          await frame(i+(sign<0?'-front':'-rear'))
        }
        renderer.setSize(1400,480)
        camera.aspect=1400/480
        camera.updateProjectionMatrix()
        for(const sign of [-1,1]){
          const side=i+(sign<0?'-left':'-right')
          key.position.x=6*sign
          camera.position.set(sign*Math.max(12,h*1.75),2.1,0)
          camera.lookAt(0,2.1,0)
          const pose=open=>train.update(0,0,sign<0?open:0,sign>0?open:0,36000,line.stops[1].name,true)
          pose(0)
          const closed=await frame(side)
          pose(1)
          if(await frame(side+'-open')===closed)throw new Error(side+' did not open')
        }
        key.position.x=4
      }else await frame(i)
      train.dispose()
      if(train.cars.some(car=>car.parent))throw new Error(i+' still in scene')
    }
    renderer.dispose()
  },{choices:selected.length?selected:choices,inspect})
  assert.deepEqual(errors,[])
  console.log((selected.length||choices.length)*(inspect?6:1),'views saved in',dest)
}finally{await browser.close()}
