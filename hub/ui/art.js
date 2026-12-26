const ctx=document.querySelector("canvas").getContext("2d");
let seed=42;
function random(){seed=seed*16807%2147483647;return seed/2147483647}
function box(x,y,w,h,color){
 ctx.fillStyle=color;
 ctx.fillRect(Math.floor(x),Math.floor(y),Math.ceil(w),Math.ceil(h));
}
const sky=ctx.createLinearGradient(0,0,0,132);
["#1c2047","#414c8a","#9488ce","#ffabb1","#ffdaaa"].forEach((c,i)=>sky.addColorStop(i/4,c));
box(0,0,480,190,sky);
for(let i=0;i<160;i++)box(random()*480,random()*74,1,1,"#ffffff88");
for(let i=0;i<44;i++){
 const x=random()*480,y=30+random()*66;
 for(let j=0;j<5;j++)box(x+random()*36,y+random()*5,random()*23,2,"#ffb9d52b");
}
for(let y=-20;y<=20;y++){
 const r=Math.round(Math.sqrt(400-y*y));
 box(344-r,57+y,2*r,1,"#fff4ce");
}
function pine(x,y,h,shade){
 box(x,y-h,2,h,shade);
 for(let j=1;j<=6;j++){
 const r=Math.floor(h*(j+1)/35);
 box(x-r,y-h+j*h/9,r*2+2,h/7,shade);
 }
}
for(let layer=0;layer<3;layer++){
 const color=["#8470a2","#545684","#303f68"][layer];
 let drift=0;
 for(let x=0;x<480;x+=3){
 drift=drift*.91+random()*5-2.5;
 const y=85+layer*14+Math.sin(x/24+layer)*12+Math.sin(x/9)*5+drift;
 box(x,y,3,145-y,color);
 if(layer===2 && random()<.53)pine(x,y+3,5+random()*10,color);
 }
}
box(0,134,480,56,"#465d89");
for(let i=0;i<590;i++){
 const x=random()*480,y=random()*56;
 box(x,134+y,random()*18,1,Math.abs(x-340)<random()*45?"#ffcdb2aa":"#a3b6d638");
}
for(let side of [1,-1]){
 for(let d=0;d<170;d+=6){
 const x=side===1?d:480-d;
 const y=99+d*.54+Math.floor(Math.sin(d/20)*6);
 box(x,y,7,100,"#172740");box(x,y,7,3,"#386566");
 if(random()<.63)pine(x,y,16+random()*55,"#14243d");
 }
}
for(let i=0;i<30;i++){
 let x=190+random()*130;
 pine(x,176+random()*19,8+random()*40,"#121f35");
}
box(0,184,315,7,"#121f35");
