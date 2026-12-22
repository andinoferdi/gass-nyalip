// Node scripts/asset-sources.mjs checks runtime coverage and records the exact local files.
import { readdirSync, statSync, writeFileSync } from "node:fs";
import { deepEqual } from "node:assert/strict";

const root = new URL("../public/pass/", import.meta.url);
const ph = "https://dl.polyhaven.org/file/ph-assets/";
const three = "https://raw.githubusercontent.com/mrdoob/three.js/r180/";
const khronos = "https://github.com/KhronosGroup/glTF-Sample-Assets/blob/main/Models/CarConcept/";
const cc0 = "https://creativecommons.org/publicdomain/zero/1.0/";
const assets = [];
const add = (file,meta) => assets.push({file, bytes:statSync(new URL(file,root)).size,...meta});

for(const [id,use] of Object.entries({
  asphalt_01:"Road and weathered lane markings",
  dry_ground_rocks:"Shoulders",
  rock_face_03:"Boulders, slopes and mountain ridges",
  cliff_side:"Cliff and boulder faces",
  withered_grass:"Dry verges"
})) {
  for(const pass of ["diff","nor_gl"]) {
    add(id+"_"+pass+".webp",{
      use,source:"https://polyhaven.com/a/"+id,credit:"Poly Haven",
      original:ph+"Textures/jpg/1k/"+id+"/"+id+"_"+pass+"_1k.jpg",
      license:cc0,change:"1024 × 1024 JPEG converted to WebP",
      channel:pass==="diff"?"base color, sRGB":"normal, OpenGL linear"
    });
  }
}

add("sunset.jpg",{
  use:"Equirectangular sky, vehicle reflections and environment lighting",
  source:"https://polyhaven.com/a/grasslands_sunset",license:cc0,
  original:ph+"HDRIs/extra/Tonemapped%20JPG/grasslands_sunset.jpg",
  credit:"Grasslands Sunset by Dimitrios Savva and Jarod Guest, Poly Haven",
  change:"4096 × 2048 JPEG from the prior local world manifest, graded and oriented at runtime"
});

for(const file of ["coupe.mesh","coupe-lo.mesh","occlusion.webp"]) {
  add(file,{
    use:file==="coupe.mesh"?"Player car":file==="coupe-lo.mesh"?"Rival and traffic":"Ambient occlusion for the player car",
    source:khronos+"README.md",
    original:"https://raw.githubusercontent.com/KhronosGroup/glTF-Sample-Assets/main/Models/CarConcept/glTF-Binary/CarConcept.glb",
    credit:"Car Concept by Eric Chadwick, Darmstadt Graphics Group GmbH, 2024. Based on a public domain model by Unity Fan.",
    license:"https://creativecommons.org/licenses/by/4.0/",
    terms:khronos+"LICENSE.md",
    change:"Imported into Blender 5.3, cleaned, decimated, regrouped and packed. Extracted AO at 1024 px. New materials, plate and details. Source logos excluded."
  });
}

for(const file of ["driver.mesh","face.webp"]) {
  add(file,{
    use:"Driver head and skin",credit:"Infinite, 3D head scan by Lee Perry-Smith / Infinite-Realities",
    source:"https://github.com/mrdoob/three.js/tree/r180/examples/models/gltf/LeePerrySmith",
    original:three+"examples/models/gltf/LeePerrySmith/"+(file==="driver.mesh"?"LeePerrySmith.glb":"Map-COL.jpg"),
    license:"https://creativecommons.org/licenses/by/3.0/",
    change:"Mesh cleaned and decimated in Blender, image converted to WebP. Hair and clothing shaded at runtime."
  });
}

add("mark.svg",{use:"Game icon",credit:"Original for Gass Nyalip",source:"public/pass/mark.svg"});
deepEqual(assets.map(a=>a.file).sort(),readdirSync(root).filter(n=>n!=="credits.json").sort());

const manifest = {
  title:"Gass Nyalip asset credits", assets,
  originals:{
    "src/game/landscape.mjs":"Terrain and mountain meshes, stone shapes, shrubs, grass tufts, poles, wires, posts, guardrails and finish banner",
    "src/game/models.mjs":"Vehicle detailing, clothing, contact shadows and plate",
    "src/app/page.tsx and globals.css":"HUD, lettering with local system fonts and controls",
    "src/game/game.mjs":"Synthesized engine, tire and impact sounds. No audio samples."
  },
  engine:{
    name:"Three.js r180",source:"https://github.com/mrdoob/three.js/tree/r180/build",
    files:["three.core.min.js","three.module.min.js"],credit:"© 2010–2025 three.js authors",
    license:"MIT, src/game/vendor/THREE-LICENSE.txt",
    origin:"Unmodified browser modules from the local threejs-create-photo-grid-ripples example"
  }
};
writeFileSync(new URL("credits.json",root),JSON.stringify(manifest,null,2)+"\n");
console.log(assets.length,"assets accounted for,",assets.reduce((s,a)=>s+a.bytes,0),"bytes");
