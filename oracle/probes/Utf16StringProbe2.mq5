// Original MT5 oracle probe 2: UTF-16 array offsets, NUL handling, split/trim/case corners.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
void WI(const string key, const long value) { W(key, IntegerToString(value)); }
void WB(const string key, const bool value) { W(key, value ? "1" : "0"); }
string Units(const string s, const int limit = 16)
{
   ushort u[];
   ResetLastError();
   int n = StringToShortArray(s, u);
   int e = GetLastError();
   string out = "r=" + IntegerToString(n) + ",sz=" + IntegerToString(ArraySize(u)) +
                ",e=" + IntegerToString(e) + ",u=";
   int cap = ArraySize(u);
   if(cap > limit)
      cap = limit;
   for(int i = 0; i < cap; i++)
   {
      if(i > 0)
         out += ",";
      out += IntegerToString((long)u[i]);
   }
   return out;
}
void WU(const string key, const string s) { W(key, Units(s)); }
string ArrayU(const ushort &u[])
{
   string out = "sz=" + IntegerToString(ArraySize(u)) + ",u=";
   for(int i = 0; i < ArraySize(u) && i < 12; i++)
   {
      if(i > 0)
         out += ",";
      out += IntegerToString((long)u[i]);
   }
   return out;
}
string ArrayC(const char &c[])
{
   string out = "sz=" + IntegerToString(ArraySize(c)) + ",u=";
   for(int i = 0; i < ArraySize(c) && i < 12; i++)
   {
      if(i > 0)
         out += ",";
      out += IntegerToString((long)(uchar)c[i]);
   }
   return out;
}

void OnStart()
{
   g_file = FileOpen("utf16_string_probe2.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) { Print("UTF162_OPEN_FAILED ", GetLastError()); return; }
   string high = ShortToString(0xD83D);
   string low = ShortToString(0xDE00);
   string emoji = high + low;
   string mixed = "A" + emoji + "B";

   int starts[] = {-10, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5};
   for(int i = 0; i < ArraySize(starts); i++)
   {
      int s = starts[i];
      WU("substr.start." + IntegerToString(s) + ".2", StringSubstr(mixed, s, 2));
      WU("substr.start." + IntegerToString(s) + ".neg", StringSubstr(mixed, s));
   }
   WU("substr.method.-1.2", mixed.Substr(-1, 2));
   WU("substr.method.-2.2", mixed.Substr(-2, 2));
   WU("substr.method.3.1", mixed.Substr(3, 1));

   WI("find.empty.0", StringFind(mixed, ""));
   WI("find.empty.2", StringFind(mixed, "", 2));
   WI("find.empty.99", StringFind(mixed, "", 99));
   WI("find.start.99", StringFind(mixed, "B", 99));
   WI("find.low.0", StringFind(mixed, low));
   WI("find.hi.low", StringFind(mixed, high + low));
   WI("find.partial.low.hi", StringFind(mixed, low + high));
   WI("find.method.empty.2", mixed.Find("", 2));

   string parts[];
   int se = StringSplit(mixed, "", parts);
   WI("split.str.empty.count", se);
   WI("split.str.empty.size", ArraySize(parts));
   for(int i = 0; i < ArraySize(parts) && i < 8; i++)
      WU("split.str.empty." + IntegerToString(i), parts[i]);
   string partsm[];
   int sm = mixed.Split("", partsm);
   WI("split.method.str.empty.count", sm);
   WI("split.method.str.empty.size", ArraySize(partsm));
   string parts0[];
   int s0 = StringSplit("abc", (ushort)0, parts0);
   WI("split.zero.ascii.count", s0);
   for(int i = 0; i < ArraySize(parts0) && i < 8; i++)
      WU("split.zero.ascii." + IntegerToString(i), parts0[i]);

   string z1 = ShortToString(0);
   WU("zero.short0", z1);
   WI("zero.short0.len", StringLen(z1));
   string z2 = CharToString(0);
   WU("zero.char0", z2);
   string z3 = "ABC";
   WI("zero.set.ret", StringSetCharacter(z3, 1, 0));
   WU("zero.set.text", z3);
   WI("zero.set.len", StringLen(z3));
   string z4 = "ABC";
   WI("zero.set.end.ret", StringSetCharacter(z4, 2, 0));
   WU("zero.set.end.text", z4);
   WI("zero.set.end.len", StringLen(z4));
   string z5 = "AB";
   bool z5r = StringInit(z5, 3, 0);
   WB("zero.init.ret", z5r);
   WU("zero.init.text", z5);
   string z6 = "AB";
   bool z6r = StringFill(z6, 0);
   WB("zero.fill.ret", z6r);
   WU("zero.fill.text", z6);

   ushort a1[];
   int n1 = StringToShortArray(mixed, a1, 0, -1);
   WI("toshort.0.neg.ret", n1);
   W("toshort.0.neg", ArrayU(a1));
   ushort a2[];
   int n2 = StringToShortArray(mixed, a2, 1, 2);
   WI("toshort.1.2.ret", n2);
   W("toshort.1.2", ArrayU(a2));
   ushort a3[];
   int n3 = StringToShortArray(mixed, a3, 1, -1);
   WI("toshort.1.neg.ret", n3);
   W("toshort.1.neg", ArrayU(a3));
   ushort a4[];
   int n4 = StringToShortArray(mixed, a4, -1, 2);
   WI("toshort.-1.2.ret", n4);
   W("toshort.-1.2", ArrayU(a4));
   ushort a5[];
   int n5 = StringToShortArray(mixed, a5, 0, 0);
   WI("toshort.0.0.ret", n5);
   W("toshort.0.0", ArrayU(a5));
   ushort a6[];
   int n6 = StringToShortArray(mixed, a6, 0, 1);
   WI("toshort.0.1.ret", n6);
   W("toshort.0.1", ArrayU(a6));
   ushort a7[];
   int n7 = StringToShortArray(mixed, a7, 6, 2);
   WI("toshort.6.2.ret", n7);
   W("toshort.6.2", ArrayU(a7));
   ushort a8[];
   int n8 = StringToShortArray(mixed, a8, 0, 10);
   WI("toshort.0.10.ret", n8);
   W("toshort.0.10", ArrayU(a8));

   char c1[];
   int cn1 = StringToCharArray(mixed, c1, 0, -1);
   WI("tochar.0.neg.ret", cn1);
   W("tochar.0.neg", ArrayC(c1));
   char c2[];
   int cn2 = StringToCharArray(mixed, c2, 1, 2);
   WI("tochar.1.2.ret", cn2);
   W("tochar.1.2", ArrayC(c2));
   char c3[];
   int cn3 = StringToCharArray(mixed, c3, 1, -1);
   WI("tochar.1.neg.ret", cn3);
   W("tochar.1.neg", ArrayC(c3));
   char c4[];
   int cn4 = StringToCharArray(mixed, c4, 0, 0);
   WI("tochar.0.0.ret", cn4);
   W("tochar.0.0", ArrayC(c4));

   string enc = ShortToString(0x00E9) + ShortToString(0x00FF) + ShortToString(0x4E2D) +
                ShortToString(0x20AC) + ShortToString(0x0100) + ShortToString(0xD83D) +
                ShortToString(0xDE00) + ShortToString(0x0080) + ShortToString(0x009F);
   char c5[];
   int cn5 = StringToCharArray(enc, c5);
   WI("tochar.enc.ret", cn5);
   W("tochar.enc.sz", IntegerToString(ArraySize(c5)));
   W("tochar.enc", ArrayC(c5));

   char bytes[] = {0x41, 0x80, 0x81, 0x8D, 0x8F, 0x90, 0x9D, 0xA0, 0xAD, 0xE9, 0xC3, 0xA9, 0xFF, 0};
   WU("fromchar.cp1252", CharArrayToString(bytes));
   WU("fromchar.cp1252.start3.count4", CharArrayToString(bytes, 3, 4));
   WU("fromchar.cp1252.count0", CharArrayToString(bytes, 0, 0));
   char bytes2[] = {0x41, 0, 0x42, 0x43};
   WU("fromchar.nul.default", CharArrayToString(bytes2));
   WU("fromchar.nul.count4", CharArrayToString(bytes2, 0, 4));

   ushort units[] = {65, 0, 66, 25991, 0xD83D, 0xDE00, 0x20AC, 0};
   WU("fromshort.stop", ShortArrayToString(units));
   WU("fromshort.count3", ShortArrayToString(units, 0, 3));
   WU("fromshort.count8", ShortArrayToString(units, 0, 8));
   WU("fromshort.start4.count2", ShortArrayToString(units, 4, 2));
   WU("fromshort.start2.count10", ShortArrayToString(units, 2, 10));

   int ws[] = {9, 10, 11, 12, 13, 32, 0};
   for(int i = 0; i < ArraySize(ws); i++)
   {
      string s = ShortToString(ws[i]) + "A";
      int removed = StringTrimLeft(s);
      WI("trim.left.code." + IntegerToString(ws[i]), removed);
      WU("trim.left.code." + IntegerToString(ws[i]) + ".text", s);
      string s2 = "A" + ShortToString(ws[i]);
      int removed2 = StringTrimRight(s2);
      WI("trim.right.code." + IntegerToString(ws[i]), removed2);
      WU("trim.right.code." + IntegerToString(ws[i]) + ".text", s2);
   }

   string sharp = ShortToString(0x00DF);
   bool shr = StringToUpper(sharp);
   WB("case.sharp.ret", shr);
   WU("case.sharp.text", sharp);
   string dotted = ShortToString(0x0130);
   bool dor = StringToLower(dotted);
   WB("case.dotted.ret", dor);
   WU("case.dotted.text", dotted);
   string hi = high + "a" + low;
   bool hir = StringToUpper(hi);
   WB("case.surrogate.ret", hir);
   WU("case.surrogate.text", hi);

   WI("compare.emoji.private", StringCompare(emoji, ShortToString(0xE000), true));
   WI("compare.emoji.private.nocase", StringCompare(emoji, ShortToString(0xE000), false));
   WI("compare.high.low", StringCompare(high, low, true));
   WI("compare.embedded.nul", StringCompare(z3, "A", true));

   string fmt = StringFormat("%.2s|%3s", mixed, mixed);
   WU("format.prec2.width3", fmt);
   string fmtc = StringFormat("%c%c", 0, 0xD83D);
   WU("format.c.zero.high", fmtc);
   WI("format.c.len", StringLen(fmtc));

   FileClose(g_file);
   Print("UTF16_STRING_PROBE2_DONE");
}
