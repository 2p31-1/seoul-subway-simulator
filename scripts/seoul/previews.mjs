// Run with the Vite server listening. Render the same meshes used in the game.
import {chromium} from 'playwright'
import {writeFile} from 'node:fs/promises'
const browser=await chromium.launch({executablePath:process.env.CHROME,args:['--enable-unsafe-swiftshader']})
try {
  const page=await browser.newPage()
  page.on('console',m=>{if(m.type()==='error')console.error(m.text().slice(0,400))})
  await page.route('**/model-preview.html',route=>route.fulfill({contentType:'text/html',body:'<html lang="ko"><link rel="icon" href="data:,"></html>'}))
  await page.goto('http://127.0.0.1:'+Number(process.env.PORT||5287)+'/model-preview.html')
  const choices=process.argv.length>2?process.argv.slice(2):[...'123456789abcdefghijklmnop',
    '2S','2D','9X','eX','311047','5111','312014','1G-1','1G-311047','1G-5111','1G-312014']
  const results=await page.evaluate(async choices=>{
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
    const result=[]
    for(const i of choices){
      const shuttle=i.startsWith('1G-')
      const vehicle=shuttle?i.slice(3):i.length>2?i:undefined
      const code=shuttle?'K1G':vehicle?'K1':'K'+i,line=network[code]??network[code.slice(0,2)]
      const train=makeTrain(code,line.stops.at(-1).name,'',line.stops,{vehicle})
      train.cars.forEach((car,j)=>{car.position.z=line.train.length*j;scene.add(car)})
      renderer.render(scene,camera)
      result.push(renderer.domElement.toDataURL('image/webp',.94).split(',')[1])
      train.dispose()
    }
    return result
  },choices)
  for(const [i,data] of results.entries())await writeFile('public/art/seoul/'+choices[i]+'.webp',Buffer.from(data,'base64'))
}finally{await browser.close()}
