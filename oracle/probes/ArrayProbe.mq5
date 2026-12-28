// Original MT5 oracle probe: array fill/remove/reverse/swap/insert/sort/search values.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
void WI(const string key, const long value) { W(key, IntegerToString(value)); }
void WB(const string key, const bool value) { W(key, value ? "1" : "0"); }
string DI(const int &a[])
{
   string out = "[";
   for(int i = 0; i < ArraySize(a); i++)
   {
      if(i > 0) out += ",";
      out += IntegerToString(a[i]);
   }
   return out + "]";
}
string DD(const double &a[])
{
   string out = "[";
   for(int i = 0; i < ArraySize(a); i++)
   {
      if(i > 0) out += ",";
      out += DoubleToString(a[i], 4);
   }
   return out + "]";
}
string DS(const string &a[])
{
   string out = "[";
   for(int i = 0; i < ArraySize(a); i++)
   {
      if(i > 0) out += ",";
      out += "\"" + a[i] + "\"";
   }
   return out + "]";
}
void DynI(int &d[], const int &src[])
{
   int n = ArraySize(src);
   ArrayResize(d, n);
   for(int i = 0; i < n; i++) d[i] = src[i];
}
void DynS(string &d[], const string &src[])
{
   int n = ArraySize(src);
   ArrayResize(d, n);
   for(int i = 0; i < n; i++) d[i] = src[i];
}
void OnStart()
{
   g_file = FileOpen("array_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;

   int t5[] = {1, 2, 3, 4, 5};
   int t3[] = {1, 2, 3};
   int t23[] = {2, 3};
   int t24[] = {2, 4};
   int t4[] = {1, 4, 7};
   int emptyT[] = {};

   // ArrayFill
   int fs[5] = {0, 0, 0, 0, 0};
   ResetLastError();
   ArrayFill(fs, 1, 3, 7);
   WI("fill.static.err", GetLastError());
   W("fill.static", DI(fs));

   int fd[];
   DynI(fd, t5);
   ResetLastError();
   ArrayFill(fd, 0, 5, 9);
   WI("fill.dyn.err", GetLastError());
   W("fill.dyn", DI(fd));
   WB("fill.dyn.isdyn", ArrayIsDynamic(fd));

   int fz[5] = {1, 2, 3, 4, 5};
   ResetLastError();
   ArrayFill(fz, 1, 0, 8);
   WI("fill.zero.err", GetLastError());
   W("fill.zero", DI(fz));

   // ArrayRemove
   int rd1[];
   DynI(rd1, t5);
   ResetLastError();
   bool rr1 = ArrayRemove(rd1, 1, 2);
   W("remove.dyn", DI(rd1));
   WB("remove.dyn.ret", rr1);
   WI("remove.dyn.size", ArraySize(rd1));
   WI("remove.dyn.err", GetLastError());
   WB("remove.dyn.isdyn", ArrayIsDynamic(rd1));

   int rs[5] = {1, 2, 3, 4, 5};
   ResetLastError();
   bool rrs = ArrayRemove(rs, 1, 2);
   W("remove.static", DI(rs));
   WB("remove.static.ret", rrs);
   WI("remove.static.size", ArraySize(rs));
   WI("remove.static.err", GetLastError());

   int rd2[];
   DynI(rd2, t5);
   ResetLastError();
   bool rr2 = ArrayRemove(rd2, 1);
   W("remove.twoargs", DI(rd2));
   WB("remove.twoargs.ret", rr2);
   WI("remove.twoargs.size", ArraySize(rd2));
   WI("remove.twoargs.err", GetLastError());

   int rd3[];
   DynI(rd3, t3);
   ResetLastError();
   bool rr3 = ArrayRemove(rd3, 0, 3);
   W("remove.all", DI(rd3));
   WB("remove.all.ret", rr3);
   WI("remove.all.size", ArraySize(rd3));
   WI("remove.all.err", GetLastError());
   WB("remove.all.isdyn", ArrayIsDynamic(rd3));

   int rd6[];
   DynI(rd6, t5);
   ResetLastError();
   bool rr6 = ArrayRemove(rd6, 1, 0);
   W("remove.zero", DI(rd6));
   WB("remove.zero.ret", rr6);
   WI("remove.zero.size", ArraySize(rd6));
   WI("remove.zero.err", GetLastError());

   // ArrayReverse
   int vd1[];
   DynI(vd1, t5);
   ResetLastError();
   bool vr1 = ArrayReverse(vd1);
   W("reverse.dyn.default", DI(vd1));
   WB("reverse.dyn.default.ret", vr1);
   WI("reverse.dyn.default.err", GetLastError());

   int vs1[5] = {1, 2, 3, 4, 5};
   ResetLastError();
   bool vr2 = ArrayReverse(vs1);
   W("reverse.static.default", DI(vs1));
   WB("reverse.static.default.ret", vr2);
   WI("reverse.static.default.err", GetLastError());

   int vd2[];
   DynI(vd2, t5);
   ResetLastError();
   bool vr3 = ArrayReverse(vd2, 1);
   W("reverse.twoargs", DI(vd2));
   WB("reverse.twoargs.ret", vr3);
   WI("reverse.twoargs.err", GetLastError());

   int vd3[];
   DynI(vd3, t5);
   ResetLastError();
   bool vr4 = ArrayReverse(vd3, 1, 3);
   W("reverse.sub", DI(vd3));
   WB("reverse.sub.ret", vr4);
   WI("reverse.sub.err", GetLastError());

   int vd7[];
   DynI(vd7, t5);
   ResetLastError();
   bool vr8 = ArrayReverse(vd7, 1, 0);
   W("reverse.zero", DI(vd7));
   WB("reverse.zero.ret", vr8);
   WI("reverse.zero.err", GetLastError());

   // ArraySwap
   int swad[];
   DynI(swad, t3);
   int swbd[];
   DynI(swbd, t23);
   ResetLastError();
   bool sw1 = ArraySwap(swad, swbd);
   W("swap.dyn.a", DI(swad));
   W("swap.dyn.b", DI(swbd));
   WB("swap.dyn.ret", sw1);
   WI("swap.dyn.a.size", ArraySize(swad));
   WI("swap.dyn.b.size", ArraySize(swbd));
   WB("swap.dyn.a.isdyn", ArrayIsDynamic(swad));
   WB("swap.dyn.b.isdyn", ArrayIsDynamic(swbd));
   WI("swap.dyn.err", GetLastError());

   int swsa[3] = {1, 2, 3};
   int swdb[];
   DynI(swdb, t24);
   ResetLastError();
   bool sw2 = ArraySwap(swsa, swdb);
   W("swap.sd.a", DI(swsa));
   W("swap.sd.b", DI(swdb));
   WB("swap.sd.ret", sw2);
   WI("swap.sd.a.size", ArraySize(swsa));
   WI("swap.sd.b.size", ArraySize(swdb));
   WB("swap.sd.a.isdyn", ArrayIsDynamic(swsa));
   WB("swap.sd.b.isdyn", ArrayIsDynamic(swdb));
   WI("swap.sd.err", GetLastError());

   int sws1[2] = {1, 2};
   int sws2[3] = {3, 4, 5};
   ResetLastError();
   bool sw3 = ArraySwap(sws1, sws2);
   W("swap.ss.a", DI(sws1));
   W("swap.ss.b", DI(sws2));
   WB("swap.ss.ret", sw3);
   WI("swap.ss.a.size", ArraySize(sws1));
   WI("swap.ss.b.size", ArraySize(sws2));
   WI("swap.ss.err", GetLastError());

   int swself[];
   DynI(swself, t3);
   ResetLastError();
   bool sw4 = ArraySwap(swself, swself);
   W("swap.self", DI(swself));
   WB("swap.self.ret", sw4);
   WI("swap.self.err", GetLastError());

   string swst1[] = {"b", "a"};
   string swst2[] = {"c"};
   ResetLastError();
   bool sw5 = ArraySwap(swst1, swst2);
   W("swap.str.a", DS(swst1));
   W("swap.str.b", DS(swst2));
   WB("swap.str.ret", sw5);
   WI("swap.str.err", GetLastError());

   int swa1[];
   DynI(swa1, t23);
   int swa2[];
   DynI(swa2, t3);
   ArraySetAsSeries(swa1, true);
   ArraySetAsSeries(swa2, false);
   ResetLastError();
   bool sw6 = ArraySwap(swa1, swa2);
   WB("swap.series.a", ArrayGetAsSeries(swa1));
   WB("swap.series.b", ArrayGetAsSeries(swa2));
   W("swap.series.a.vals", DI(swa1));
   W("swap.series.b.vals", DI(swa2));
   WB("swap.series.ret", sw6);

   // ArrayInsert
   int id1[];
   DynI(id1, t4);
   int is1src[] = {2, 3};
   ResetLastError();
   bool ir1 = ArrayInsert(id1, is1src, 1, 0, 2);
   W("insert.dyn.staticsrc", DI(id1));
   WB("insert.dyn.staticsrc.ret", ir1);
   WI("insert.dyn.staticsrc.size", ArraySize(id1));
   WB("insert.dyn.staticsrc.isdyn", ArrayIsDynamic(id1));
   WI("insert.dyn.staticsrc.err", GetLastError());

   int id2[];
   DynI(id2, t4);
   int is2[];
   DynI(is2, is1src);
   ResetLastError();
   bool ir2 = ArrayInsert(id2, is2, 1);
   W("insert.three", DI(id2));
   WB("insert.three.ret", ir2);
   WI("insert.three.size", ArraySize(id2));
   WI("insert.three.err", GetLastError());

   int id3[];
   DynI(id3, t4);
   int is3[];
   DynI(is3, is1src);
   ResetLastError();
   bool ir3 = ArrayInsert(id3, is3, 1, 1);
   W("insert.four", DI(id3));
   WB("insert.four.ret", ir3);
   WI("insert.four.size", ArraySize(id3));
   WI("insert.four.err", GetLastError());

   int id4[];
   DynI(id4, t4);
   int is4[];
   DynI(is4, is1src);
   ResetLastError();
   bool ir4 = ArrayInsert(id4, is4, 3, 0, 2);
   W("insert.append", DI(id4));
   WB("insert.append.ret", ir4);
   WI("insert.append.size", ArraySize(id4));
   WI("insert.append.err", GetLastError());

   int id7[5] = {1, 4, 7, 0, 0};
   int is7[];
   DynI(is7, is1src);
   ResetLastError();
   bool ir7 = ArrayInsert(id7, is7, 1, 0, 2);
   W("insert.static", DI(id7));
   WB("insert.static.ret", ir7);
   WI("insert.static.size", ArraySize(id7));
   WI("insert.static.err", GetLastError());

   int id9[];
   DynI(id9, t4);
   int is9[];
   DynI(is9, is1src);
   ResetLastError();
   bool ir9 = ArrayInsert(id9, is9, 1, 0, 0);
   W("insert.zero", DI(id9));
   WB("insert.zero.ret", ir9);
   WI("insert.zero.size", ArraySize(id9));
   WI("insert.zero.err", GetLastError());

   int id10[];
   DynI(id10, t4);
   int is10[];
   DynI(is10, is1src);
   ResetLastError();
   bool ir10 = ArrayInsert(id10, is10, 1, 2, 1);
   W("insert.srcatend", DI(id10));
   WB("insert.srcatend.ret", ir10);
   WI("insert.srcatend.size", ArraySize(id10));
   WI("insert.srcatend.err", GetLastError());

   int id12[];
   DynI(id12, t3);
   ResetLastError();
   bool ir12 = ArrayInsert(id12, id12, 1, 0, 2);
   W("insert.self", DI(id12));
   WB("insert.self.ret", ir12);
   WI("insert.self.size", ArraySize(id12));
   WI("insert.self.err", GetLastError());

   int id13[];
   DynI(id13, t4);
   int is13[];
   DynI(is13, t4);
   ResetLastError();
   bool ir13 = ArrayInsert(id13, is13, 0, 0, 2);
   W("insert.prefix", DI(id13));
   WB("insert.prefix.ret", ir13);
   WI("insert.prefix.size", ArraySize(id13));
   WI("insert.prefix.err", GetLastError());

   int id14[];
   DynI(id14, t4);
   int is14[];
   DynI(is14, emptyT);
   ResetLastError();
   bool ir14 = ArrayInsert(id14, is14, 1, 0, 0);
   W("insert.emptysrc", DI(id14));
   WB("insert.emptysrc.ret", ir14);
   WI("insert.emptysrc.size", ArraySize(id14));
   WI("insert.emptysrc.err", GetLastError());

   int id15[];
   DynI(id15, emptyT);
   int is15[];
   DynI(is15, is1src);
   ResetLastError();
   bool ir15 = ArrayInsert(id15, is15, 0);
   W("insert.emptydest", DI(id15));
   WB("insert.emptydest.ret", ir15);
   WI("insert.emptydest.size", ArraySize(id15));
   WI("insert.emptydest.err", GetLastError());

   // ArraySort and ArrayBsearch
   int sorti[] = {3, -1, 2, 2, 0};
   ResetLastError();
   bool sr1 = ArraySort(sorti);
   W("sort.int", DI(sorti));
   WB("sort.int.ret", sr1);
   WI("sort.int.err", GetLastError());

   int sortedi[] = {1, 2, 2, 2, 3, 5};
   WI("bsearch.int.2", ArrayBsearch(sortedi, 2));
   WI("bsearch.int.3", ArrayBsearch(sortedi, 3));
   WI("bsearch.int.0", ArrayBsearch(sortedi, 0));
   WI("bsearch.int.6", ArrayBsearch(sortedi, 6));
   int bdup[] = {2, 2, 2};
   WI("bsearch.dup.all", ArrayBsearch(bdup, 2));
   int bsingle[] = {7};
   WI("bsearch.single.hit", ArrayBsearch(bsingle, 7));
   WI("bsearch.single.misslow", ArrayBsearch(bsingle, 1));
   WI("bsearch.single.misshigh", ArrayBsearch(bsingle, 9));
   int bempty[];
   WI("bsearch.empty", ArrayBsearch(bempty, 1));
   double bd[] = {-2.5, 0.0, 1.5, 3.0};
   WI("bsearch.double.0", ArrayBsearch(bd, 0.0));
   WI("bsearch.double.miss", ArrayBsearch(bd, 2.0));

   string sortstr[] = {"b", "A", "a", "B", "C", "c", "aa", "AA", "ab", "Ab", "aB", "AB", "z", "Z", "0", "_"};
   ResetLastError();
   bool sr2 = ArraySort(sortstr);
   W("sort.str", DS(sortstr));
   WB("sort.str.ret", sr2);
   WI("sort.str.err", GetLastError());

   string cmp_pairs[][2] =
   {
      {"a", "A"}, {"A", "a"}, {"aa", "AA"}, {"ab", "aB"}, {"Ab", "aB"}, {"a", "aa"}, {"B", "a"}, {"_", "0"}, {"Z", "z"}
   };
   for(int i = 0; i < 9; i++)
   {
      string a = cmp_pairs[i][0];
      string b = cmp_pairs[i][1];
      W("cmp." + IntegerToString(i), IntegerToString(StringCompare(a, b)) + "|"
         + IntegerToString(StringCompare(a, b, false)) + "|" + a + ":" + b);
   }


   FileClose(g_file);
   Print("ARRAY_PROBE_DONE");
}
