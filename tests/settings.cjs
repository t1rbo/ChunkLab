const fs = require("node:fs"), vm = require("node:vm"), assert = require("node:assert/strict");
const html = fs.readFileSync("hub/ui/index.html","utf8");
const source = fs.readFileSync("hub/ui/app.js","utf8");
async function check(storage) {
  const elements = {};
  const select = key => {
    if(key.startsWith("#") && !key.includes(" ")) assert.ok(html.includes('id="'+key.slice(1)+'"'),key);
    return elements[key] ??= {dataset:{},replaceChildren(){},append(){}};
  };
  let args;
  const invoke = async (name,data)=>{
    if(name==="state")return {ready:true,startup:{},java:{},rust:{},name:"Player",progress:[]};
    if(name==="diagnose")return {cpu:"CPU",gpu:["GPU"],threads:8,total:16384,free:9000,disk:23000,plan:{name:"Баланс",ram:4,distance:8,particles:1}};
    if(name==="run")args=data;
  };
  const context={localStorage:{...storage,removeItem(){}},document:{querySelector:select,querySelectorAll:()=>[],createElement:()=>({append(){}})},window:{__TAURI__:{core:{invoke}}},setupProfiles(){},renderProfiles(){},setInterval(){}};
  vm.runInNewContext(source,context);
  await new Promise(resolve=>setImmediate(resolve));
  const auto=select("#auto"),ram=select("#ram");
  assert.equal(auto.checked,!storage.ram);
  if(storage.ram) assert.equal(ram.value,"7");
  auto.checked=true;auto.onchange();
  assert.equal(ram.value,4);
  assert.equal(ram.disabled,true);
  select("#applyGraphics").checked=true;
  await select("#play").onclick();
  assert.equal(args.auto,true);
  assert.equal(args.applyGraphics,true);
  assert.equal(args.ram,4096);
  auto.checked=false;auto.onchange();
  assert.equal(ram.disabled,false);
  if(storage.ram)assert.equal(ram.value,"7");
  await select("#play").onclick();
  assert.equal(args.applyGraphics,false);
  assert.equal(args.auto,false);
}
Promise.all([check({}),check({ram:"7"})]).then(()=>console.log("Settings checks passed"));
