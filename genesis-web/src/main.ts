import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { TransformControls } from 'three/addons/controls/TransformControls.js';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import './style.css';

type SceneObject = {
  id: string; type: 'ground'|'building'|'vehicle'|'prop'|'light';
  model?: string; position: [number,number,number]; rotation?: [number,number,number];
  scale?: [number,number,number]; prompt?: string; light_type?: 'directional'|'point'; color?: [number,number,number]; intensity?: number; direction?: [number,number,number];
};
type SceneFile = { schema_version: string; scene: { name: string; prompt?: string; objects: SceneObject[] } };

const initial: SceneFile = {
  schema_version: '0.4',
  scene: { name: 'Harbor Outpost', prompt: 'A small harbor-side outpost with a warehouse, watchtower, utility cart, and supply crates.', objects: [
    {id:'ground_01',type:'ground',model:'assets/models/ground.glb',position:[0,0,0],scale:[24,1,16]},
    {id:'warehouse_01',type:'building',model:'assets/models/warehouse.glb',position:[2,0,1],rotation:[0,90,0],scale:[5,4,4]},
    {id:'watchtower_01',type:'building',model:'assets/models/watchtower.glb',position:[-7,0,-3],scale:[2,8,2]},
    {id:'utility_cart_01',type:'vehicle',model:'assets/models/utility_cart.glb',position:[4,0.55,-4],rotation:[0,25,0],scale:[1.5,1,2]},
    {id:'supply_crates_01',type:'prop',model:'assets/models/supply_crates.glb',position:[0.5,0.7,4],scale:[2,1.4,1.2]},
    {id:'sun',type:'light',light_type:'directional',color:[1,0.92,0.78],intensity:2, direction:[-0.5,-1,-0.25],position:[0,10,0],rotation:[-35,-25,0],scale:[1,1,1]}
  ]}
};

const app = document.querySelector<HTMLDivElement>('#app')!;
app.innerHTML = `
  <header class="topbar">
    <div class="brand"><div class="brand-mark">G</div><div><b>GENESIS</b><span>ENGINE</span></div></div>
    <div class="menu"><button>File</button><button>Edit</button><button>View</button><button>Create</button><button>Tools</button><button>Window</button><button>Help</button></div>
    <div class="top-actions"><span class="project-chip"><i></i> HARBOR OUTPOST</span><button class="btn subtle" id="openBtn">Open</button><button class="btn primary" id="saveBtn">Save Scene</button></div>
  </header>
  <nav class="toolbar">
    <div class="tool-group"><button class="tool active" data-tool="select" title="Select (Q)">↖ <span>Select</span></button><button class="tool" data-tool="translate" title="Move (W)">✥ <span>Move</span></button><button class="tool" data-tool="rotate" title="Rotate (E)">⟳ <span>Rotate</span></button><button class="tool" data-tool="scale" title="Scale (R)">⤢ <span>Scale</span></button></div>
    <div class="tool-divider"></div>
    <button class="icon-btn" id="addCube" title="Add cube">＋</button><button class="icon-btn" id="focusBtn" title="Focus selected">◎</button>
    <div class="toolbar-spacer"></div><span class="mode-label">EDITOR MODE</span><button class="play-btn" disabled title="Runtime not implemented yet">▶ Play</button>
  </nav>
  <main class="workspace">
    <aside class="panel outliner">
      <div class="panel-heading"><div><span class="panel-icon">☷</span> WORLD OUTLINER</div><button class="panel-action" id="addObject" title="Add object">＋</button></div>
      <div class="panel-search"><span>⌕</span><input id="searchObjects" placeholder="Search objects..." /></div>
      <div class="scene-root"><span class="chevron">⌄</span><span class="folder-icon">▰</span><b id="sceneLabel">Harbor Outpost</b><small id="objectCount">6</small></div>
      <div id="hierarchy" class="hierarchy"></div>
      <div class="panel-footer"><span class="status-dot"></span> All changes local until saved</div>
    </aside>
    <section class="viewport-shell">
      <div class="viewport-top"><div class="viewport-tabs"><span class="tab active">◈ Viewport</span><span class="tab">Scene</span></div><div class="viewport-controls"><button id="gridToggle" class="mini-btn active">▦ Grid</button><button id="axisToggle" class="mini-btn active">XYZ</button><button id="cameraReset" class="mini-btn">Reset View</button></div></div>
      <div id="viewport" class="viewport">
        <div class="viewport-overlay"><span class="view-pill">PERSPECTIVE</span><span class="view-pill">LIT</span></div>
        <div class="axis-widget"><span class="axis-y">Y</span><span class="axis-x">X</span><span class="axis-z">Z</span><div class="axis-center"></div></div>
        <div class="viewport-hint">Drag to orbit <b>·</b> Scroll to zoom <b>·</b> Right-drag to pan</div>
      </div>
      <div class="viewport-bottom"><span>WORLD SPACE</span><span id="selectionStatus">No object selected</span><span>UNITS: METERS</span></div>
    </section>
    <aside class="panel inspector">
      <div class="panel-heading"><div><span class="panel-icon">◫</span> DETAILS</div><button class="panel-action" id="resetTransform" title="Reset transform">↺</button></div>
      <div id="inspectorContent" class="inspector-content"><div class="empty-state"><div class="empty-icon">◇</div><b>No object selected</b><span>Select an object in the viewport or World Outliner to inspect its properties.</span></div></div>
    </aside>
  </main>
  <section class="content-panel">
    <div class="content-heading"><div><span class="panel-icon">▤</span> CONTENT BROWSER</div><div class="content-path">PROJECT <span>›</span> ASSETS <span>›</span> MODELS</div><div class="content-actions"><button class="mini-btn" id="importModel">Import GLB</button><button class="mini-btn" id="loadScene">Open Scene JSON</button></div></div>
    <div class="asset-grid" id="assetGrid"><div class="asset-tile folder-tile"><div class="asset-thumb">▰</div><b>Models</b><small>Folder</small></div><div class="asset-tile folder-tile"><div class="asset-thumb">▰</div><b>Materials</b><small>Folder</small></div><div class="asset-tile folder-tile"><div class="asset-thumb">▰</div><b>Scenes</b><small>Folder</small></div><div class="asset-empty">No imported GLB assets found. Use Import GLB to add a model.</div></div>
  </section>
  <footer class="statusbar"><span><i class="status-dot"></i> READY</span><span>GENESIS SCENE FORMAT 0.4</span><span class="status-right">Web Editor Preview · 3D viewport powered by Three.js</span></footer>
  <input id="fileInput" type="file" accept=".json,application/json" hidden />
  <input id="modelInput" type="file" accept=".glb,.gltf,model/gltf-binary,model/gltf+json" multiple hidden />
`;

const $ = <T extends HTMLElement>(selector:string) => document.querySelector<T>(selector)!;
const viewport = $('#viewport');
const world = new THREE.Scene();
world.background = new THREE.Color('#252b34');
const camera = new THREE.PerspectiveCamera(55,1,0.1,1000);
camera.position.set(19,15,22);
const renderer = new THREE.WebGLRenderer({antialias:true});
renderer.setPixelRatio(Math.min(devicePixelRatio,2));
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = THREE.PCFSoftShadowMap;
renderer.outputColorSpace = THREE.SRGBColorSpace;
renderer.toneMapping = THREE.ACESFilmicToneMapping;
renderer.toneMappingExposure = 1.15;
viewport.appendChild(renderer.domElement);
const orbit = new OrbitControls(camera,renderer.domElement);
orbit.target.set(0,1,0); orbit.enableDamping=true; orbit.dampingFactor=.07;
const transform = new TransformControls(camera,renderer.domElement);
world.add(transform.getHelper());
transform.addEventListener('dragging-changed',(e:any)=>orbit.enabled=!e.value);
const hemi = new THREE.HemisphereLight(0xc8d8ed,0x39404a,2.0); world.add(hemi);
const sun = new THREE.DirectionalLight(0xffe0b0,3.2); sun.position.set(-12,24,10); sun.castShadow=true; sun.shadow.mapSize.set(2048,2048); world.add(sun);
const grid = new THREE.GridHelper(60,60,'#718398','#3c4653'); grid.position.y=.012; world.add(grid);
const axes = new THREE.AxesHelper(3); axes.position.set(0,.03,0); world.add(axes);
const groundMat = new THREE.MeshStandardMaterial({color:'#596b67',roughness:.94});
const ground = new THREE.Mesh(new THREE.BoxGeometry(48,.18,32),groundMat); ground.position.y=-.1; ground.receiveShadow=true; ground.name='Ground Surface'; world.add(ground);

let sceneFile:SceneFile = structuredClone(initial);
let selected:THREE.Object3D|null=null;
const objectMap = new Map<string,THREE.Object3D>();
const modelFiles = new Map<string,File>();
const objectColors:Record<string,string>={building:'#8999ad',vehicle:'#c68c4d',prop:'#b58d62',ground:'#647a75',light:'#ffd27a'};

function makePlaceholder(item:SceneObject):THREE.Object3D {
  let mesh:THREE.Object3D;
  if(item.type==='light') {
    const bulb=new THREE.Mesh(new THREE.SphereGeometry(.32,20,14),new THREE.MeshStandardMaterial({color:'#ffd27a',emissive:'#ffb84d',emissiveIntensity:2}));
    const icon=new THREE.PointLight(0xffd08a,35,18); bulb.add(icon); mesh=bulb;
  } else if(item.type==='ground') {
    mesh=new THREE.Mesh(new THREE.BoxGeometry(2,.08,2),new THREE.MeshStandardMaterial({color:objectColors.ground,roughness:.9}));
  } else if(item.type==='building') {
    const group=new THREE.Group();
    const body=new THREE.Mesh(new THREE.BoxGeometry(1,1,1),new THREE.MeshStandardMaterial({color:objectColors.building,roughness:.82}));
    body.position.y=.5; body.castShadow=true; body.receiveShadow=true; group.add(body);
    const roof=new THREE.Mesh(new THREE.ConeGeometry(.78,.42,4),new THREE.MeshStandardMaterial({color:'#4b5969',roughness:.9}));
    roof.position.y=1.2; roof.rotation.y=Math.PI/4; roof.castShadow=true; group.add(roof); mesh=group;
  } else if(item.type==='vehicle') {
    const group=new THREE.Group();
    const body=new THREE.Mesh(new THREE.BoxGeometry(1.6,.55,2.2),new THREE.MeshStandardMaterial({color:objectColors.vehicle,metalness:.18,roughness:.55})); body.position.y=.62; body.castShadow=true; group.add(body);
    const cabin=new THREE.Mesh(new THREE.BoxGeometry(1.25,.55,1),new THREE.MeshStandardMaterial({color:'#283a4b',metalness:.35,roughness:.25})); cabin.position.set(0,1.12,-.12); group.add(cabin);
    for(const x of [-.86,.86]) for(const z of [-.72,.72]) {const w=new THREE.Mesh(new THREE.CylinderGeometry(.28,.28,.16,20),new THREE.MeshStandardMaterial({color:'#171a1f',roughness:.9}));w.rotation.z=Math.PI/2;w.position.set(x,.35,z);group.add(w);}
    mesh=group;
  } else {
    const group=new THREE.Group();
    for(let i=0;i<3;i++){const box=new THREE.Mesh(new THREE.BoxGeometry(.9,.8,.9),new THREE.MeshStandardMaterial({color:i===1?'#9b7955':'#b18a60',roughness:.95}));box.position.set((i%2)*.95,.4+Math.floor(i/2)*.82,0);box.castShadow=true;box.receiveShadow=true;group.add(box);} mesh=group;
  }
  mesh.name=item.id; mesh.userData.sceneId=item.id; mesh.userData.sceneType=item.type;
  mesh.position.set(...item.position);
  mesh.rotation.set(...(item.rotation??[0,0,0]).map(THREE.MathUtils.degToRad) as [number,number,number]);
  mesh.scale.set(...(item.scale??[1,1,1]));
  mesh.traverse(o=>{if((o as THREE.Mesh).isMesh){o.castShadow=true;o.receiveShadow=true;}});
  return mesh;
}
function renderScene() {
  for(const obj of objectMap.values()) world.remove(obj);
  objectMap.clear();
  for(const item of sceneFile.scene.objects) {
    const obj=makePlaceholder(item); world.add(obj); objectMap.set(item.id,obj);
  }
  if(selected) {selected=null;transform.detach();}
  drawHierarchy(); drawInspector();
}
function drawHierarchy() {
  const root=$('#hierarchy'); root.innerHTML='';
  const query=$<HTMLInputElement>('#searchObjects').value.toLowerCase();
  for(const item of sceneFile.scene.objects) {
    if(!item.id.toLowerCase().includes(query)&&!item.type.includes(query)) continue;
    const row=document.createElement('button'); row.className='tree-row'+(selected?.userData.sceneId===item.id?' selected':''); row.innerHTML=`<span class="tree-chevron">›</span><span class="type-icon ${item.type}">${item.type==='light'?'☼':item.type==='building'?'▥':item.type==='vehicle'?'▰':item.type==='ground'?'▱':'▦'}</span><span class="tree-name">${item.id}</span><span class="tree-type">${item.type}</span>`;
    row.addEventListener('click',()=>selectObject(objectMap.get(item.id)??null)); root.appendChild(row);
  }
  $('#objectCount').textContent=String(sceneFile.scene.objects.length);
  $('#sceneLabel').textContent=sceneFile.scene.name;
}
function selectObject(obj:THREE.Object3D|null) {
  selected=obj;
  if(obj){transform.attach(obj);$('#selectionStatus').textContent=String(obj.userData.sceneId); } else {transform.detach();$('#selectionStatus').textContent='No object selected';}
  drawHierarchy();drawInspector();
}
function drawInspector() {
  const panel=$('#inspectorContent');
  if(!selected){panel.innerHTML='<div class="empty-state"><div class="empty-icon">◇</div><b>No object selected</b><span>Select an object in the viewport or World Outliner to inspect its properties.</span></div>';return;}
  const id=String(selected.userData.sceneId);
  const item=sceneFile.scene.objects.find(o=>o.id===id); if(!item)return;
  const vector=(label:string,key:'position'|'rotation'|'scale',values:number[])=>`<div class="field-label">${label}</div><div class="vector-row">${values.map((v,i)=>`<label class="vector-cell"><span>${'XYZ'[i]}</span><input type="number" step="0.1" data-vector="${key}" data-index="${i}" value="${Number(v.toFixed(3))}"></label>`).join('')}</div>`;
  panel.innerHTML=`<div class="object-summary"><div class="object-avatar">${item.type==='light'?'☼':item.type==='building'?'▥':item.type==='vehicle'?'▰':item.type==='ground'?'▱':'▦'}</div><div><b>${item.id}</b><span>${item.type.toUpperCase()}</span></div></div>
  <div class="property-section"><div class="section-title">TRANSFORM <span>⌄</span></div>${vector('Location','position',item.position)}${vector('Rotation · Degrees','rotation',item.rotation??[0,0,0])}${vector('Scale','scale',item.scale??[1,1,1])}</div>
  <div class="property-section"><div class="section-title">SCENE OBJECT <span>⌄</span></div><div class="field-label">Object ID</div><input class="wide-input" id="objectId" value="${item.id}" /><div class="field-label">Object Type</div><div class="read-only">${item.type}</div><div class="field-label">Model Reference</div><div class="read-only muted">${item.model??'Procedural light'}</div></div>`;
  panel.querySelectorAll<HTMLInputElement>('[data-vector]').forEach(input=>input.addEventListener('change',()=>{
    const key=input.dataset.vector as 'position'|'rotation'|'scale';const idx=Number(input.dataset.index);const value=Number(input.value);
    if(!Number.isFinite(value))return;
    const values=key==='position'?item.position:(item[key]??(key==='rotation'?[0,0,0]:[1,1,1])) as [number,number,number];
    values[idx]=key==='scale'?Math.max(.001,value):value;
    if(key==='rotation')item.rotation=values;if(key==='scale')item.scale=values;
    if(key==='position')selected!.position.set(...values);if(key==='rotation')selected!.rotation.set(...values.map(THREE.MathUtils.degToRad) as [number,number,number]);if(key==='scale')selected!.scale.set(...values);
  }));
  $('#objectId').addEventListener('change',()=>{
    const next=($('#objectId') as HTMLInputElement).value.trim().toLowerCase().replace(/[^a-z0-9_]/g,'_');
    if(!next||sceneFile.scene.objects.some(o=>o.id===next&&o.id!==id))return;
    item.id=next;selected!.userData.sceneId=next;selected!.name=next;drawHierarchy();drawInspector();
  });
}
function addCube() {
  let id='prop_cube';let n=1;while(sceneFile.scene.objects.some(o=>o.id===id)){id=`prop_cube_${n++}`;}
  const item:SceneObject={id,type:'prop',model:'assets/models/cube.glb',position:[0,1,0],rotation:[0,0,0],scale:[1,1,1]};
  sceneFile.scene.objects.push(item);const obj=makePlaceholder(item);world.add(obj);objectMap.set(id,obj);selectObject(obj);
}
function saveScene() {
  const data=JSON.stringify(sceneFile,null,2);const blob=new Blob([data],{type:'application/json'});
  const url=URL.createObjectURL(blob);const a=document.createElement('a');a.href=url;a.download=`${sceneFile.scene.name.toLowerCase().replace(/[^a-z0-9]+/g,'-')}.json`;a.click();URL.revokeObjectURL(url);
}
function loadSceneFile(file:File) {
  const reader=new FileReader();reader.onload=()=>{try{
    const parsed=JSON.parse(String(reader.result)) as SceneFile;
    if(parsed.schema_version!=='0.4'||!parsed.scene?.name||!Array.isArray(parsed.scene.objects))throw new Error('Expected Genesis scene schema v0.4 with scene.name and scene.objects.');
    const ids=new Set<string>();
    for(const o of parsed.scene.objects){if(!o.id||ids.has(o.id)||!Array.isArray(o.position)||o.position.length!==3)throw new Error('Scene contains an invalid or duplicate object ID or position.');ids.add(o.id);}
    sceneFile=parsed;renderScene();$('#sceneLabel').textContent=sceneFile.scene.name;
  }catch(e){alert(`Could not open scene: ${e instanceof Error?e.message:'Invalid JSON'}`);}};
  reader.readAsText(file);
}
function resize() {
  const w=viewport.clientWidth,h=viewport.clientHeight;if(!w||!h)return;
  camera.aspect=w/h;camera.updateProjectionMatrix();renderer.setSize(w,h,false);
}
new ResizeObserver(resize).observe(viewport);resize();
renderer.domElement.addEventListener('pointerdown',()=>{});
renderer.domElement.addEventListener('click',event=>{
  if(transform.dragging)return;
  const rect=renderer.domElement.getBoundingClientRect();const mouse=new THREE.Vector2(((event.clientX-rect.left)/rect.width)*2-1,-((event.clientY-rect.top)/rect.height)*2+1);
  const ray=new THREE.Raycaster();ray.setFromCamera(mouse,camera);
  const targets=[...objectMap.values()];const hit=ray.intersectObjects(targets,true)[0];
  let obj=hit?.object??null;while(obj&&!obj.userData.sceneId)obj=obj.parent;selectObject(obj);
});
function animate(){requestAnimationFrame(animate);orbit.update();renderer.render(world,camera);}animate();
document.querySelectorAll<HTMLButtonElement>('[data-tool]').forEach(btn=>btn.addEventListener('click',()=>{
  document.querySelectorAll('[data-tool]').forEach(b=>b.classList.remove('active'));btn.classList.add('active');
  const mode=btn.dataset.tool;if(mode==='translate')transform.setMode('translate');else if(mode==='rotate')transform.setMode('rotate');else if(mode==='scale')transform.setMode('scale');else transform.detach();
}));
$('#addCube').addEventListener('click',addCube);$('#addObject').addEventListener('click',addCube);
$('#saveBtn').addEventListener('click',saveScene);$('#openBtn').addEventListener('click',()=>$('#fileInput').click());$('#loadScene').addEventListener('click',()=>$('#fileInput').click());
$('#fileInput').addEventListener('change',e=>{const file=(e.target as HTMLInputElement).files?.[0];if(file)loadSceneFile(file);});
$('#searchObjects').addEventListener('input',drawHierarchy);
$('#gridToggle').addEventListener('click',()=>{grid.visible=!grid.visible;$('#gridToggle').classList.toggle('active',grid.visible);});
$('#axisToggle').addEventListener('click',()=>{axes.visible=!axes.visible;$('#axisToggle').classList.toggle('active',axes.visible);});
$('#cameraReset').addEventListener('click',()=>{camera.position.set(19,15,22);orbit.target.set(0,1,0);orbit.update();});
$('#focusBtn').addEventListener('click',()=>{if(selected){orbit.target.copy(selected.position);orbit.update();}});
$('#resetTransform').addEventListener('click',()=>{if(!selected)return;const id=String(selected.userData.sceneId);const item=sceneFile.scene.objects.find(o=>o.id===id);if(!item)return;item.position=[0,0,0];item.rotation=[0,0,0];item.scale=[1,1,1];selected.position.set(0,0,0);selected.rotation.set(0,0,0);selected.scale.set(1,1,1);drawInspector();});
$('#importModel').addEventListener('click',()=>$('#modelInput').click());
$('#modelInput').addEventListener('change',e=>{const files=(e.target as HTMLInputElement).files;if(!files)return;const loader=new GLTFLoader();for(const f of files){modelFiles.set(f.name,f);const id=f.name.replace(/\\.glb$/i,'').toLowerCase().replace(/[^a-z0-9_]/g,'_')||'imported_model';const unique=(()=>{let candidate=id,n=1;while(sceneFile.scene.objects.some(o=>o.id===candidate))candidate=`${id}_${n++}`;return candidate;})();const tile=document.createElement('div');tile.className='asset-tile';tile.innerHTML=`<div class="asset-thumb model-thumb">◇</div><b>${f.name}</b><small>GLB · Local session</small>`;$('#assetGrid').append(tile);f.arrayBuffer().then(buffer=>loader.parse(buffer,'',gltf=>{const item:SceneObject={id:unique,type:'prop',model:`assets/models/${f.name}`,position:[0,0,0],rotation:[0,0,0],scale:[1,1,1]};const model=gltf.scene;model.name=unique;model.userData.sceneId=unique;model.userData.sceneType='prop';model.position.set(0,0,0);model.traverse(o=>{if((o as THREE.Mesh).isMesh){o.castShadow=true;o.receiveShadow=true;}});world.add(model);sceneFile.scene.objects.push(item);objectMap.set(unique,model);selectObject(model);},error=>alert(`Could not load ${f.name}: ${String(error)}`))).catch(error=>alert(`Could not read ${f.name}: ${String(error)}`));}});
window.addEventListener('keydown',e=>{if((e.target as HTMLElement).tagName==='INPUT')return;const key=e.key.toLowerCase();if(key==='q')transform.detach();if(key==='w')transform.setMode('translate');if(key==='e')transform.setMode('rotate');if(key==='r')transform.setMode('scale');if(key==='delete'&&selected){const id=String(selected.userData.sceneId);sceneFile.scene.objects=sceneFile.scene.objects.filter(o=>o.id!==id);world.remove(selected);objectMap.delete(id);selectObject(null);}});
renderScene();
