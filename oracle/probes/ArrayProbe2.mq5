// Original MT5 oracle probe: array invalid ranges, defaults, errors and search misses.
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
   g_file = FileOpen("array_probe2.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   int t5[] = {1,2,3,4,5};
   int t3[] = {1,2,3};
   int t4[] = {1,4,7};
   int s23[] = {2,3};
   int emptyT[] = {};
   int d[];
   int s[];
   int neg = -1;

   // ArrayRemove invalid/edges
   DynI(d, t3); ResetLastError();
   W("rm.atend", (ArrayRemove(d,3,1) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, t3); ResetLastError();
   W("rm.beyond", (ArrayRemove(d,5,1) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, t5); ResetLastError();
   W("rm.overcount", (ArrayRemove(d,1,10) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, t5); ResetLastError();
   W("rm.negstart", (ArrayRemove(d,neg,1) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, t5); ResetLastError();
   W("rm.negcount", (ArrayRemove(d,1,neg) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, emptyT); ResetLastError();
   W("rm.empty", (ArrayRemove(d,0,1) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   int srem[5] = {1,2,3,4,5};
   ResetLastError();
   W("rm.static.default", (ArrayRemove(srem,1) ? "1" : "0") + "|" + DI(srem) + "|" + IntegerToString(GetLastError()));

   // ArrayReverse invalid/edges
   DynI(d, t5); ResetLastError();
   W("rv.atend", (ArrayReverse(d,5) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, t5); ResetLastError();
   W("rv.beyond", (ArrayReverse(d,7,2) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, t5); ResetLastError();
   W("rv.overcount", (ArrayReverse(d,2,10) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, t5); ResetLastError();
   W("rv.negcount", (ArrayReverse(d,1,neg) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, t5); ResetLastError();
   W("rv.negstart", (ArrayReverse(d,neg,2) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, emptyT); ResetLastError();
   W("rv.empty", (ArrayReverse(d) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));

   // ArrayFill boundaries
   int fz[5] = {1,2,3,4,5};
   ResetLastError();
   ArrayFill(fz,5,0,9);
   WI("fl.atendzero.err", GetLastError());
   W("fl.atendzero", DI(fz));
   DynI(d, emptyT);
   ResetLastError();
   ArrayFill(d,0,0,9);
   WI("fl.emptyzero.err", GetLastError());
   W("fl.emptyzero", DI(d));

   // ArrayInsert invalid/edges
   DynI(d, t4); DynI(s, s23); ResetLastError();
   W("in.dstbeyond", (ArrayInsert(d,s,6,0,1) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, t4); DynI(s, s23); ResetLastError();
   W("in.srcend0", (ArrayInsert(d,s,1,2,0) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, t4); DynI(s, s23); ResetLastError();
   W("in.srcenddef", (ArrayInsert(d,s,1,2) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, t4); DynI(s, s23); ResetLastError();
   W("in.srcbeyond", (ArrayInsert(d,s,1,4,1) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, t4); DynI(s, s23); ResetLastError();
   W("in.overcount", (ArrayInsert(d,s,1,0,10) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, t4); DynI(s, s23); ResetLastError();
   W("in.negcount", (ArrayInsert(d,s,1,0,neg) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   DynI(d, t4); DynI(s, s23); ResetLastError();
   W("in.negdst", (ArrayInsert(d,s,neg,0,1) ? "1" : "0") + "|" + DI(d) + "|" + IntegerToString(GetLastError()));
   int sdest[3] = {1,4,7}; DynI(s, s23); ResetLastError();
   W("in.static.overflow", (ArrayInsert(sdest,s,1,0,2) ? "1" : "0") + "|" + DI(sdest) + "|" + IntegerToString(GetLastError()));
   int sdest2[2] = {1,4}; DynI(s, s23); ResetLastError();
   W("in.static.exactoverflow", (ArrayInsert(sdest2,s,1,0,2) ? "1" : "0") + "|" + DI(sdest2) + "|" + IntegerToString(GetLastError()));

   // ArraySwap dynamic strings
   string s1t[] = {"b","a"};
   string s2t[] = {"c","d","e"};
   string ss1[]; string ss2[];
   DynS(ss1, s1t); DynS(ss2, s2t);
   ResetLastError();
   W("swap.dynstr", (ArraySwap(ss1,ss2) ? "1" : "0") + "|" + DS(ss1) + "|" + DS(ss2) + "|" + IntegerToString(GetLastError()));

   // ArraySort double and string
   double sd[] = {1.5,-2.0,0.0,10.5,-0.0};
   ResetLastError();
   bool sdr = ArraySort(sd);
   W("sort.double", DD(sd) + "|" + (sdr ? "1" : "0") + "|" + IntegerToString(GetLastError()));
   string strsort[] = {"b","A","a"};
   ResetLastError();
   bool strr = ArraySort(strsort);
   W("sort.strshort", DS(strsort) + "|" + (strr ? "1" : "0") + "|" + IntegerToString(GetLastError()));

   // ArrayBsearch miss pattern
   double bd[] = {-2.5,0.0,1.5,3.0};
   double qd[] = {-4.0,-2.5,-1.0,0.0,0.5,1.5,2.0,2.5,3.0,4.0};
   for(int i = 0; i < ArraySize(qd); i++)
      WI("bs.d." + DoubleToString(qd[i],1), ArrayBsearch(bd, qd[i]));
   int bi[] = {10,20,30};
   int qi[] = {5,10,15,20,25,30,35};
   for(int i = 0; i < ArraySize(qi); i++)
      WI("bs.i." + IntegerToString(qi[i]), ArrayBsearch(bi, qi[i]));
   double bd2[] = {-2.5,0.0,1.5,3.0};
   int qi2[] = {-2,0,1,2,3,4};
   for(int i = 0; i < ArraySize(qi2); i++)
      WI("bs.di." + IntegerToString(qi2[i]), ArrayBsearch(bd2, qi2[i]));

   FileClose(g_file);
   Print("ARRAY_PROBE2_DONE");
}
