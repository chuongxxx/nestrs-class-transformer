// Run with class-transformer@0.5.1 and reflect-metadata@0.2.2 installed.
require('reflect-metadata');
const assert = require('node:assert/strict');
const ct = require('class-transformer');
assert.equal(require('class-transformer/package.json').version, '0.5.1');
class Dto {}
class WithDefault { constructor() { this.count = 7; } }
for (const [prop, type] of [['count', Number], ['live', Boolean], ['code', String]]) {
  ct.Type(() => type)(Dto.prototype, prop);
  ct.Expose()(Dto.prototype, prop);
}
ct.Expose({name: 'displayName'})(Dto.prototype, 'label');
ct.Expose({groups: ['staff']})(Dto.prototype, 'staff');
ct.Expose()(Dto.prototype, 'tag');
ct.Transform(({value}) => typeof value === 'string' ? value.toUpperCase() : value, {groups:['staff']})(Dto.prototype, 'tag');
ct.Exclude()(Dto.prototype, 'privateField');
ct.Expose()(WithDefault.prototype, 'count');
ct.Type(() => Number)(WithDefault.prototype, 'count');

const rows = [];
function add(kind, value, opts = {}) {
  const options = {excludeExtraneousValues:true, exposeUnsetFields:false, ...opts};
  const result = kind === 'plain'
    ? ct.plainToInstance(Dto, value, options)
    : kind === 'output'
      ? ct.instanceToPlain(Object.assign(new Dto(), value), options)
      : ct.plainToInstance(WithDefault, value, options);
  rows.push({kind, value, options, expected: JSON.parse(JSON.stringify(result))});
}
for (const value of [null,'', ' ', ' 15 ', '1.25', '0x10', '0o10', '0b10', 'bad', 'Infinity', true, false, 0, 23, {}, ['1','2',null]]) {
  add('plain', {count: value, displayName:'Ada', privateField:'omit'});
}
for (const value of [null,'','false','true',true,false,0,-1,{},[0,'']]) {
  add('plain', {live:value});
  add('plain', {code:value});
}
for (const groups of [undefined, [], ['staff'], ['else']]) {
  for (const kind of ['plain','output']) {
    add(kind,{displayName:'Ada',label:'Ada',tag:'abc',staff:'internal',privateField:'omit'}, {groups});
  }
}
for (const value of [{},{count:null},{count:'11'}]) {
  add('defaults',value,{exposeDefaultValues:true});
}
add('plain',[{displayName:'A',count:'3',unknown:1},{displayName:'B',count:null}]);
add('plain',{displayName:'Ada',count:null,unknown:1});
console.log(JSON.stringify(rows, null, 2));
