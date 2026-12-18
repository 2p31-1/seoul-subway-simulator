// 웹판을 앱에 넣을 페이지로 빌드한다. node build.mjs <출력 폴더>
// 웹의 빌드(scripts/build.mjs)와 같은 도구와 설정을 쓰고, 장면 렌더러와 브라우저
// 대역만 바꾼다. public/의 자료는 scripts/copy-scene.sh가 따로 복사한다.
import {build} from 'vite'
import {closeSync,openSync,readdirSync,readSync} from 'node:fs'
import {fileURLToPath} from 'node:url'
import {resolve} from 'node:path'
import {sceneRenderer} from '../../metal/js/host/build.mjs'
import {imageSize} from '../../metal/js/host/node.mjs'

const here=fileURLToPath(new URL('.',import.meta.url)),root=resolve(here,'../../..')
function sizes(){
  const out={},head=Buffer.alloc(1<<16)
  for(const name of readdirSync(root+'/public',{recursive:true})){
    if(!/\.(png|jpe?g|webp|hdr)$/.test(name))continue
    const file=openSync(root+'/public/'+name)
    readSync(file,head,0,head.length,0)
    closeSync(file)
    out[name]=imageSize(head)
  }
  return out
}
await build({
  root,configFile:false,publicDir:false,base:'./',logLevel:'warn',
  define:{'import.meta.env.PROD':'false'},
  plugins:[{
    name:'seoul-page',enforce:'pre',
    transformIndexHtml:{order:'pre',handler:html=>html.replace(/\s*<link [^>]*>/g,'')
      .replace('/src/seoul/main.ts','/native/ios/Scene/page.js')},
    resolveId(id,importer){
      if(id==='virtual:image-sizes')return '\0image-sizes'
      if(id==='./dom.js'&&importer?.includes('/metal/js/host/'))return here+'browser.js'
      if(id==='./scene/world.ts'&&importer===root+'/src/game.ts')return here+'world.js'
    },
    load(id){if(id==='\0image-sizes')return 'export default '+JSON.stringify(sizes())}
  },{...sceneRenderer(),enforce:'pre'}],
  build:{outDir:resolve(process.argv[2]),emptyOutDir:true,target:'es2022',chunkSizeWarningLimit:4000,
    rolldownOptions:{input:root+'/index.html'}}
})
