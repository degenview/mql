// Original MetaEditor probe: conversion warnings reported alongside invalid binary operators.
void Invalid()
{
   string s = "abc";
   int i = 1;
   double d = 1.5;
   bool b = true;
   color c = clrRed;
   datetime t = D'2026.01.02 03:04:05';
   int r1 = s * i;
   int r2 = i * s;
   int r3 = s - i;
   int r4 = i - s;
   int r5 = s / i;
   int r6 = s % i;
   bool r7 = s < i;
   bool r8 = i < s;
   bool r9 = s <= i;
   bool r10 = s > i;
   bool r11 = s >= i;
   bool r12 = s == i;
   bool r13 = s != i;
   int r14 = s & i;
   int r15 = s | i;
   int r16 = s ^ i;
   int r17 = s << i;
   int r18 = s >> i;
   string r19 = s + i;
   string r20 = i + s;
   string r21 = s + d;
   int r22 = s + s;
   int r23 = b * s;
   int r24 = c * s;
   int r25 = t * s;
   Print(r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11, r12, r13, r14, r15, r16, r17, r18, r19, r20, r21, r22, r23, r24, r25);
}
void OnStart()
{
   Invalid();
}
