import type {Fit} from './fitout.ts'

// Gimpo Goldline platforms below ground, photographed between 2019 and 2026.
// docs/seoul-goldline.md lists the pictures behind each row.
export const goldline:Record<string,Fit>={
  // Gurae: one island, fare gates at both ends, a wavy light well.
  G101:{floor:0xd3d0ca,inlay:['long',0x55585b],wall:0xe9e8e4,panel:[1.2,.9],bond:true,skirt:.13,roof:3.42,ceiling:0xdadcdd,
    form:'cove',lights:[],stairs:-1},
  // Masan: tall narrow panels with double joints and square lights.
  G102:{floor:0xd6d3cc,pads:true,inlay:['bars',0x4b4d50],wall:0xe6e4df,panel:[.62,3.4],skirt:.15,roof:3.3,ceiling:0xd6d8d8,
    lights:[[2.5,'panel',3],[4.3,'panel',3]],stairs:-1},
  // Janggi: a lit trough and a folded paper-like wall top.
  G103:{floor:0xd2cfc9,pads:true,inlay:['bars',0x494b4e],wall:0xe9e7e2,panel:[1.6,3.4],skirt:.15,roof:3.3,ceiling:0xdcdedf,
    form:'fold',lights:[[2.4,'cross',1.9]],stairs:-1},
  // Unyang: a barrel vault, with dark ribbed uprights along the wall.
  G104:{floor:0xd0cdc6,pads:true,inlay:['bars',0x54565a],wall:0xe9e8e4,panel:[1.5,.98],skirt:.14,roof:3.2,ceiling:0xdee0e0,
    form:'vault',strips:[.62,4.7],lights:[[1.5,'panel',2.8],[-.6,'panel',2.8]],stairs:-1},
  // Geolpo Bukbyeon: dark slats with cross lights in front of the doors.
  G105:{floor:0xd6d3cd,pads:true,wall:0xe8e7e2,panel:[1.5,.75],bond:true,skirt:.14,roof:3.3,ceiling:0xdadcdc,
    form:'slats',lights:[[1.15,'spot',1.6],[2.05,'cross',1.5],[-1.25,'cross',3.6]],niche:true,stairs:1},
  // Sau: one unbroken line of light, downlights over the doors, timber recesses.
  G106:{floor:0xd6d2cb,wall:0xe9e8e3,panel:[1.3,.9],bond:true,skirt:.13,roof:3.3,ceiling:0xd7d9da,
    lights:[[1.3,'spot',1.5],[2.6,'line',1],[-1.1,'panel',4.2]],niche:true,stairs:-1},
  // Pungmu: indirect light along the doors, pale battens on the wall side.
  G107:{floor:0xd5d1ca,pads:true,inlay:['squares',0x5a5b5e],wall:0xe5e2da,panel:[1.4,1.1],bond:true,skirt:.14,roof:3.3,ceiling:0xc9cbcd,
    form:'battens',lights:[[2.7,'panel',3.4],[-1.3,'cross',4.6]],glow:['door'],stairs:-1},
  // Gochon: square lights down the middle, dark cross bands on the floor.
  G108:{floor:0xcfccc5,pads:true,inlay:['bands',0x6a6a6b],wall:0xe6e5e0,panel:[1.5,.8],bond:true,skirt:.14,roof:3.3,ceiling:0xd2d4d4,
    lights:[[1.3,'spot',2],[2.9,'panel',4],[-.7,'spot',2]],glow:['wall'],stairs:1},
  // Gimpo Int'l Airport: like Gochon, with a warmer floor.
  G109:{floor:0xc9c3ba,pads:true,inlay:['bands',0x66625e],wall:0xe5e4df,panel:[1.5,.8],bond:true,skirt:.14,roof:3.3,ceiling:0xd2d4d4,
    lights:[[1.3,'spot',2],[2.9,'panel',4],[-.7,'spot',2]],glow:['wall'],stairs:-1}
}
