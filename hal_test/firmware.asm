
firmware.bin:     file format binary


Disassembly of section .data:

00000000 <.data>:
   0:	20208000 	eorcs	r8, r0, r0
   4:	000000c1 	andeq	r0, r0, r1, asr #1
   8:	000001d5 	ldrdeq	r0, [r0], -r5
   c:	00000223 	andeq	r0, r0, r3, lsr #4
	...
  2c:	000001d5 	ldrdeq	r0, [r0], -r5
	...
  38:	000001d5 	ldrdeq	r0, [r0], -r5
  3c:	000001d5 	ldrdeq	r0, [r0], -r5
  40:	000001d5 	ldrdeq	r0, [r0], -r5
  44:	000001d5 	ldrdeq	r0, [r0], -r5
	...
  7c:	000001d5 	ldrdeq	r0, [r0], -r5
  80:	000001d5 	ldrdeq	r0, [r0], -r5
	...
  b0:	000001d5 	ldrdeq	r0, [r0], -r5
	...
  bc:	000001d5 	ldrdeq	r0, [r0], -r5
  c0:	f88bf000 			@ <UNDEFINED> instruction: 0xf88bf000
  c4:	49094808 	stmdbmi	r9, {r3, fp, lr}
  c8:	42812200 	addmi	r2, r1, #0, 4
  cc:	c004d001 	andgt	sp, r4, r1
  d0:	4807e7fb 	stmdami	r7, {r0, r1, r3, r4, r5, r6, r7, r8, r9, sl, sp, lr, pc}
  d4:	4a084907 	bmi	0x2124f8
  d8:	d0024281 	andle	r4, r2, r1, lsl #5
  dc:	c008ca08 	andgt	ip, r8, r8, lsl #20
  e0:	f000e7fa 			@ <UNDEFINED> instruction: 0xf000e7fa
  e4:	de00f847 	cdple	8, 0, cr15, cr0, cr7, {2}
  e8:	20200000 	eorcs	r0, r0, r0
  ec:	20200004 	eorcs	r0, r0, r4
  f0:	20200000 	eorcs	r0, r0, r0
  f4:	20200000 	eorcs	r0, r0, r0
  f8:	0000027c 	andeq	r0, r0, ip, ror r2
  fc:	af00b580 	svcge	0x0000b580
 100:	40082101 	andmi	r2, r8, r1, lsl #2
 104:	f858f000 			@ <UNDEFINED> instruction: 0xf858f000
 108:	d4d4bd80 	ldrble	fp, [r4], #3456	@ 0xd80
 10c:	af00b580 	svcge	0x0000b580
 110:	f000b082 			@ <UNDEFINED> instruction: 0xf000b082
 114:	4912f844 	ldmdbmi	r2, {r2, r6, fp, ip, sp, lr, pc}
 118:	2a00780a 	bcs	0x1e148
 11c:	2401d11a 	strcs	sp, [r1], #-282	@ 0xfffffee6
 120:	f000700c 			@ <UNDEFINED> instruction: 0xf000700c
 124:	f000f849 			@ <UNDEFINED> instruction: 0xf000f849
 128:	a801f829 	stmdage	r1, {r0, r3, r5, fp, ip, sp, lr, pc}
 12c:	f834f000 			@ <UNDEFINED> instruction: 0xf834f000
 130:	2181480c 	orrcs	r4, r1, ip, lsl #16
 134:	04206001 	strteq	r6, [r0], #-1
 138:	6408490b 	strvs	r4, [r8], #-2315	@ 0xfffff6f5
 13c:	60084a0b 	andvs	r4, r8, fp, lsl #20
 140:	bf004613 	svclt	0x00004613
 144:	d1fc1e5b 	mvnsle	r1, fp, asr lr
 148:	46136108 	ldrmi	r6, [r3], -r8, lsl #2
 14c:	1e5bbf00 	cdpne	15, 5, cr11, cr11, cr0, {0}
 150:	e7f4d1fc 	udf	#19740	@ 0x4d1c
 154:	ffd2f7ff 			@ <UNDEFINED> instruction: 0xffd2f7ff
 158:	f0004805 			@ <UNDEFINED> instruction: 0xf0004805
 15c:	46c0f845 	strbmi	pc, [r0], r5, asr #16	@ <UNPREDICTABLE>
 160:	20200000 	eorcs	r0, r0, r0
 164:	404280a8 	submi	r8, r2, r8, lsr #1
 168:	400a1290 	mulmi	sl, r0, r2
 16c:	0000962c 	andeq	r9, r0, ip, lsr #12
 170:	00000240 	andeq	r0, r0, r0, asr #4
 174:	af00b580 	svcge	0x0000b580
 178:	ffc8f7ff 			@ <UNDEFINED> instruction: 0xffc8f7ff
 17c:	af00b580 	svcge	0x0000b580
 180:	49034802 	stmdbmi	r3, {r1, fp, lr}
 184:	49036041 	stmdbmi	r3, {r0, r6, sp, lr}
 188:	bd806001 	stclt	0, cr6, [r0, #4]
 18c:	400a0800 	andmi	r0, sl, r0, lsl #16
 190:	b1000003 	tstlt	r0, r3
 194:	26000001 	strcs	r0, [r0], -r1
 198:	af00b580 	svcge	0x0000b580
 19c:	b5d0bd80 	ldrblt	fp, [r0, #3456]	@ 0xd80
 1a0:	f000af02 			@ <UNDEFINED> instruction: 0xf000af02
 1a4:	4604f814 			@ <UNDEFINED> instruction: 0x4604f814
 1a8:	40042001 	andmi	r2, r4, r1
 1ac:	41444260 	cmpmi	r4, r0, ror #4
 1b0:	f809f000 			@ <UNDEFINED> instruction: 0xf809f000
 1b4:	bdd04620 	ldcllt	6, cr4, [r0, #128]	@ 0x80
 1b8:	af00b580 	svcge	0x0000b580
 1bc:	d0012800 	andle	r2, r1, r0, lsl #16
 1c0:	f803f000 			@ <UNDEFINED> instruction: 0xf803f000
 1c4:	b672bd80 	ldrbtlt	fp, [r2], -r0, lsl #27
 1c8:	b6624770 			@ <UNDEFINED> instruction: 0xb6624770
 1cc:	f3ef4770 	vqshl.u32	q10, q8, #15
 1d0:	47708010 			@ <UNDEFINED> instruction: 0x47708010
 1d4:	af00b580 	svcge	0x0000b580
 1d8:	b580e7fe 	strlt	lr, [r0, #2046]	@ 0x7fe
 1dc:	bd80af00 	stclt	15, cr10, [r0]
 1e0:	af00b580 	svcge	0x0000b580
 1e4:	d4d4e7fe 	ldrble	lr, [r4], #2046	@ 0x7fe
 1e8:	af00b580 	svcge	0x0000b580
 1ec:	48024602 	stmdami	r2, {r1, r9, sl, lr}
 1f0:	f000212b 			@ <UNDEFINED> instruction: 0xf000212b
 1f4:	46c0f803 	strbmi	pc, [r0], r3, lsl #16	@ <UNPREDICTABLE>
 1f8:	00000250 	andeq	r0, r0, r0, asr r2
 1fc:	af00b580 	svcge	0x0000b580
 200:	1c490049 	mcrrne	0, 4, r0, r9, cr9
 204:	f800f000 			@ <UNDEFINED> instruction: 0xf800f000
 208:	af00b580 	svcge	0x0000b580
 20c:	9102b086 	smlabbls	r2, r6, r0, fp
 210:	a8039001 	stmdage	r3, {r0, ip, pc}
 214:	81012101 	tsthi	r1, r1, lsl #2
 218:	a9019204 	stmdbge	r1, {r2, r9, ip, pc}
 21c:	f7ff9103 			@ <UNDEFINED> instruction: 0xf7ff9103
 220:	b580ffdf 	strlt	pc, [r0, #4063]	@ 0xfdf
 224:	e7feaf00 	ldrb	sl, [lr, r0, lsl #30]!
 228:	5f6c6168 	svcpl	0x006c6168
 22c:	74736574 	ldrbtvc	r6, [r3], #-1396	@ 0xfffffa8c
 230:	6372732f 	cmnvs	r2, #-1140850688	@ 0xbc000000
 234:	69616d2f 	stmdbvs	r1!, {r0, r1, r2, r3, r5, r8, sl, fp, sp, lr}^
 238:	73722e6e 	cmnvc	r2, #1760	@ 0x6e0
 23c:	00000000 	andeq	r0, r0, r0
 240:	00000228 	andeq	r0, r0, r8, lsr #4
 244:	00000014 	andeq	r0, r0, r4, lsl r0
 248:	0000001e 	andeq	r0, r0, lr, lsl r0
 24c:	00000026 	andeq	r0, r0, r6, lsr #32
 250:	6c6c6163 	stclvs	1, cr6, [ip], #-396	@ 0xfffffe74
 254:	60206465 	eorvs	r6, r0, r5, ror #8
 258:	6974704f 	ldmdbvs	r4!, {r0, r1, r2, r3, r6, ip, sp, lr}^
 25c:	3a3a6e6f 	bcc	0xe9bc20
 260:	72776e75 	rsbsvc	r6, r7, #1872	@ 0x750
 264:	29287061 	stmdbcs	r8!, {r0, r5, r6, ip, sp, lr}
 268:	6e6f2060 	cdpvs	0, 6, cr2, cr15, cr0, {3}
 26c:	60206120 	eorvs	r6, r0, r0, lsr #2
 270:	656e6f4e 	strbvs	r6, [lr, #-3918]!	@ 0xfffff0b2
 274:	61762060 	cmnvs	r6, r0, rrx
 278:	0065756c 	rsbeq	r7, r5, ip, ror #10
