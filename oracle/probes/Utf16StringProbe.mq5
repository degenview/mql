// Original MT5 oracle probe: UTF-16 code-unit semantics across string built-ins and methods.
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
string MakeSurrogates(const int high, const int low)
{
   return ShortToString(high) + ShortToString(low);
}

void OnStart()
{
   g_file = FileOpen("utf16_string_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) { Print("UTF16_OPEN_FAILED ", GetLastError()); return; }

   string ascii = "ABC";
   string bmp = "A" + ShortToString(0x00E9) + "B";
   string cjk = ShortToString(0x4E2D);
   string high = ShortToString(0xD83D);
   string low = ShortToString(0xDE00);
   string emoji = high + low;
   string mixed = "A" + emoji + "B";
   string pair_x_pair = emoji + "X" + emoji;

   W("units.ascii", Units(ascii));
   W("units.bmp", Units(bmp));
   W("units.cjk", Units(cjk));
   W("units.high", Units(high));
   W("units.low", Units(low));
   W("units.emoji", Units(emoji));
   W("units.mixed", Units(mixed));
   W("units.full.cp", Units(ShortToString(0x1F600)));
   W("units.chr.bmp", Units(CharToString(0x00E9)));
   W("units.chr.full", Units(CharToString(0x1F600)));
   W("units.short.neg", Units(ShortToString(-1)));

   WI("len.ascii", StringLen(ascii));
   WI("len.bmp", StringLen(bmp));
   WI("len.emoji", StringLen(emoji));
   WI("len.mixed", StringLen(mixed));
   WI("len.mixed.method", mixed.Length());

   int idx[] = {-1, 0, 1, 2, 3, 4, 100};
   for(int i = 0; i < ArraySize(idx); i++)
      WI("get.mixed." + IntegerToString(idx[i]), StringGetCharacter(mixed, idx[i]));

   WU("substr.mixed.0.4", StringSubstr(mixed, 0, 4));
   WU("substr.mixed.1.1", StringSubstr(mixed, 1, 1));
   WU("substr.mixed.2.1", StringSubstr(mixed, 2, 1));
   WU("substr.mixed.1.2", StringSubstr(mixed, 1, 2));
   WU("substr.mixed.3.-1", StringSubstr(mixed, 3));
   WU("substr.mixed.1.0", StringSubstr(mixed, 1, 0));
   WU("substr.mixed.-1.2", StringSubstr(mixed, -1, 2));
   WU("substr.mixed.100.2", StringSubstr(mixed, 100, 2));
   WU("substr.method.1.1", mixed.Substr(1, 1));
   WU("substr.method.2.2", mixed.Substr(2, 2));

   string after_emoji = emoji + "B";
   WI("find.after.b", StringFind(after_emoji, "B"));
   WI("find.after.emoji", StringFind(after_emoji, emoji));
   WI("find.after.low", StringFind(after_emoji, low));
   WI("find.pair", StringFind(pair_x_pair, emoji, 1));
   WI("find.pair.start1", StringFind(pair_x_pair, emoji, 2));
   WI("find.method.after.b", after_emoji.Find("B"));
   WI("find.method.after.emoji", after_emoji.Find(emoji));
   WI("find.empty.after", StringFind(after_emoji, "", 1));

   string rep = pair_x_pair;
   int rc = StringReplace(rep, emoji, "Y");
   WI("replace.emoji.count", rc);
   WU("replace.emoji.text", rep);
   string reph = pair_x_pair;
   int rch = StringReplace(reph, high, "Z");
   WI("replace.high.count", rch);
   WU("replace.high.text", reph);
   string repm = mixed;
   int rcm = repm.Replace(emoji, "Q");
   WI("replace.method.count", rcm);
   WU("replace.method.text", repm);

   string parts[];
   int pc = StringSplit(mixed, (ushort)0, parts);
   WI("split.empty.count", pc);
   WI("split.empty.size", ArraySize(parts));
   for(int i = 0; i < ArraySize(parts) && i < 8; i++)
      WU("split.empty." + IntegerToString(i), parts[i]);
   string parts2[];
   int pc2 = mixed.Split((ushort)0, parts2);
   WI("split.method.count", pc2);
   for(int i = 0; i < ArraySize(parts2) && i < 8; i++)
      WU("split.method." + IntegerToString(i), parts2[i]);

   string sc = "ABC";
   int scr = StringSetCharacter(sc, 1, 0x263A);
   WI("set.bmp.ret", scr);
   WU("set.bmp.text", sc);
   string sc2 = "ABC";
   int scr2 = StringSetCharacter(sc2, 1, 0x1F600);
   WI("set.full.ret", scr2);
   WU("set.full.text", sc2);
   string sc3 = "ABC";
   WI("set.pair.high.ret", StringSetCharacter(sc3, 1, 0xD83D));
   WI("set.pair.low.ret", StringSetCharacter(sc3, 2, 0xDE00));
   WU("set.pair.text", sc3);
   string sc4 = mixed;
   WI("set.in.high.ret", StringSetCharacter(sc4, 1, 'Z'));
   WU("set.in.high.text", sc4);
   string sc5 = mixed;
   WI("set.in.low.ret", StringSetCharacter(sc5, 2, 'Z'));
   WU("set.in.low.text", sc5);
   string sc6 = "ABC";
   WI("set.oob.ret", StringSetCharacter(sc6, 10, 'Z'));
   WU("set.oob.text", sc6);
   string sc7 = "ABC";
   WI("set.neg.index.ret", StringSetCharacter(sc7, -1, 'Z'));
   WU("set.neg.index.text", sc7);
   string sc8 = "ABC";
   WI("set.neg.value.ret", StringSetCharacter(sc8, 1, -1));
   WU("set.neg.value.text", sc8);

   ushort su[];
   int sun = StringToShortArray(ascii, su);
   WI("toshort.ascii.ret", sun);
   WI("toshort.ascii.size", ArraySize(su));
   W("units.toshort.ascii", Units(ascii));
   ushort su2[];
   int sun2 = StringToShortArray(mixed, su2, 1, 2);
   WI("toshort.mixed.1.2.ret", sun2);
   WI("toshort.mixed.1.2.size", ArraySize(su2));
   string su2u = "";
   for(int i = 0; i < ArraySize(su2); i++)
      su2u += "|" + IntegerToString((long)su2[i]);
   W("vals.toshort.mixed.1.2", su2u);
   ushort su3[];
   int sun3 = StringToShortArray(mixed, su3, 1, -1);
   WI("toshort.mixed.1.neg.ret", sun3);
   WI("toshort.mixed.1.neg.size", ArraySize(su3));

   char ca[];
   int can = StringToCharArray(ascii, ca);
   WI("tochar.ascii.ret", can);
   WI("tochar.ascii.size", ArraySize(ca));
   string cav = "";
   for(int i = 0; i < ArraySize(ca); i++)
      cav += "|" + IntegerToString((long)(uchar)ca[i]);
   W("vals.tochar.ascii", cav);
   char cb[];
   int cbn = StringToCharArray(bmp, cb);
   WI("tochar.bmp.ret", cbn);
   WI("tochar.bmp.size", ArraySize(cb));
   string cbv = "";
   for(int i = 0; i < ArraySize(cb); i++)
      cbv += "|" + IntegerToString((long)(uchar)cb[i]);
   W("vals.tochar.bmp", cbv);
   char cc[];
   int ccn = StringToCharArray(mixed, cc);
   WI("tochar.mixed.ret", ccn);
   WI("tochar.mixed.size", ArraySize(cc));
   string ccv = "";
   for(int i = 0; i < ArraySize(cc) && i < 20; i++)
      ccv += "|" + IntegerToString((long)(uchar)cc[i]);
   W("vals.tochar.mixed", ccv);

   ushort from_short[] = {65, 0xD83D, 0xDE00, 66, 0, 90};
   string fsa = ShortArrayToString(from_short);
   WU("fromshort.default", fsa);
   string fsb = ShortArrayToString(from_short, 1, 2);
   WU("fromshort.1.2", fsb);
   string fsc = ShortArrayToString(from_short, 0, 4);
   WU("fromshort.0.4", fsc);
   char from_char_ascii[] = {65, 66, 67, 0, 68};
   WU("fromchar.ascii", CharArrayToString(from_char_ascii));
   char from_char_utf8[] = {0x41, 0xC3, 0xA9, 0x42, 0};
   WU("fromchar.utf8", CharArrayToString(from_char_utf8));
   char from_char_latin[] = {0x41, 0xE9, 0x42, 0};
   WU("fromchar.latin", CharArrayToString(from_char_latin));

   string triml = ShortToString(0x00A0) + "A" + ShortToString(0x3000);
   int tlr = StringTrimLeft(triml);
   WI("trim.left.nbsp.count", tlr);
   WU("trim.left.nbsp.text", triml);
   string trimr = ShortToString(0x00A0) + "A" + ShortToString(0x3000);
   int trr = StringTrimRight(trimr);
   WI("trim.right.ideo.count", trr);
   WU("trim.right.ideo.text", trimr);
   string trimtab = "\t A \t";
   WI("trim.tab.left", StringTrimLeft(trimtab));
   WU("trim.tab.left.text", trimtab);
   string trimtab2 = " \tA\t ";
   WI("trim.tab.right", StringTrimRight(trimtab2));
   WU("trim.tab.right.text", trimtab2);

   string lower = ShortToString(0x00C9) + "A";
   bool lo = StringToLower(lower);
   WB("lower.ret", lo);
   WU("lower.text", lower);
   string upper = ShortToString(0x00E9) + "a";
   bool up = StringToUpper(upper);
   WB("upper.ret", up);
   WU("upper.text", upper);

   string cf = StringFormat("%c", 0x1F600);
   WU("format.c.full", cf);
   WI("format.c.full.len", StringLen(cf));
   string sf1 = StringFormat("[%.1s]", mixed);
   WU("format.s.prec1", sf1);
   string sf2 = StringFormat("[%5s]", mixed);
   WU("format.s.width5", sf2);
   string sf3 = StringFormat("[%.3s]", mixed);
   WU("format.s.prec3", sf3);

   string ini = "AB";
   bool inir = StringInit(ini, 3, 0x1F600);
   WB("init.full.ret", inir);
   WU("init.full.text", ini);
   string ini2 = "AB";
   bool inir2 = StringInit(ini2, 3, 0xD83D);
   WB("init.surr.ret", inir2);
   WU("init.surr.text", ini2);
   string fill = "AB";
   bool fillr = StringFill(fill, 0x1F600);
   WB("fill.full.ret", fillr);
   WU("fill.full.text", fill);
   string fill2 = "A" + ShortToString(0xD83D) + "B";
   bool fillr2 = StringFill(fill2, 0xDE00);
   WB("fill.units.ret", fillr2);
   WU("fill.units.text", fill2);

   string limit = "";
   ResetLastError();
   bool ok65534 = StringInit(limit, 65534, 'x');
   WI("limit.65534.ok", ok65534 ? 1 : 0);
   WI("limit.65534.len", StringLen(limit));
   WI("limit.65534.err", GetLastError());
   ResetLastError();
   bool ok65535 = StringInit(limit, 65535, 'x');
   WI("limit.65535.ok", ok65535 ? 1 : 0);
   WI("limit.65535.len", StringLen(limit));
   WI("limit.65535.err", GetLastError());
   ResetLastError();
   bool ok65536 = StringInit(limit, 65536, 'x');
   WI("limit.65536.ok", ok65536 ? 1 : 0);
   WI("limit.65536.len", StringLen(limit));
   WI("limit.65536.err", GetLastError());

   WI("compare.emoji", StringCompare(emoji, high + low, true));
   WI("compare.case.bmp", StringCompare(ShortToString(0x00C9), ShortToString(0x00E9), true));
   WI("compare.nocase.bmp", StringCompare(ShortToString(0x00C9), ShortToString(0x00E9), false));

   FileClose(g_file);
   Print("UTF16_STRING_PROBE_DONE");
}
