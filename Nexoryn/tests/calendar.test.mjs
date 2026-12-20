import test from 'node:test';
import assert from 'node:assert/strict';
import {dayInfo} from '../src/modules/clock/vietnam.ts';

test('Tết includes the last day of a short lunar month',()=>{
  assert.deepEqual(dayInfo(new Date(2026,1,16)),{moon:'29/12',holiday:'Giao thừa'});
  assert.deepEqual(dayInfo(new Date(2026,1,17)),{moon:'1/1',holiday:'Tết Nguyên đán'});
});
test('Gregorian and lunar observances use their own dates',()=>{
  assert.equal(dayInfo(new Date(2026,3,26)).holiday,'Giỗ Tổ Hùng Vương');
  assert.equal(dayInfo(new Date(2026,8,25)).holiday,'Trung thu');
  assert.equal(dayInfo(new Date(2026,8,2)).holiday,'Quốc khánh');
});
test('Vietnamese leap months are labelled and do not repeat festivals',()=>{
  assert.equal(dayInfo(new Date(2025,6,25)).moon,'1/6N');
  assert.deepEqual(dayInfo(new Date(2023,2,22)),{moon:'1/2N',holiday:''});
});
