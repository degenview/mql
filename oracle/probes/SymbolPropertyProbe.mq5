// Original MT5 oracle probe: symbol property id validity and CopySeries edge cases.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
void OnStart()
{
   g_file = FileOpen("symbol_property_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   string sym = Symbol();
   ENUM_TIMEFRAMES per = Period();
   for(int id = 0; id <= 140; id++)
   {
      ResetLastError();
      double d = SymbolInfoDouble(sym, (ENUM_SYMBOL_INFO_DOUBLE)id);
      int de = GetLastError();
      ResetLastError();
      long i = SymbolInfoInteger(sym, (ENUM_SYMBOL_INFO_INTEGER)id);
      int ie = GetLastError();
      ResetLastError();
      string s = SymbolInfoString(sym, (ENUM_SYMBOL_INFO_STRING)id);
      int se = GetLastError();
      W("P." + IntegerToString(id),
        "de=" + IntegerToString(de) + ",dnz=" + IntegerToString(d != 0.0 ? 1 : 0) +
        ",ie=" + IntegerToString(ie) + ",inz=" + IntegerToString(i != 0 ? 1 : 0) +
        ",se=" + IntegerToString(se) + ",snz=" + IntegerToString(StringLen(s) > 0 ? 1 : 0));
   }
   double arr[];
   ResetLastError();
   int n = CopySeries(sym, per, 0, 0, COPY_RATES_CLOSE, arr);
   W("CS.count0", "v=" + IntegerToString(n) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   n = CopySeries(sym, per, 0, -1, COPY_RATES_CLOSE, arr);
   W("CS.countneg", "v=" + IntegerToString(n) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   n = CopySeries(sym, per, -1, 2, COPY_RATES_CLOSE, arr);
   W("CS.startneg", "v=" + IntegerToString(n) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   n = CopySeries(sym, per, 100000000, 2, COPY_RATES_CLOSE, arr);
   W("CS.startbig", "v=" + IntegerToString(n) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   n = CopySeries(sym, per, 0, 1000000, COPY_RATES_CLOSE, arr);
   W("CS.bigcount", "v=" + IntegerToString(n > 0 ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   W("done", "1");
   FileClose(g_file);
   Print("SYMBOL_PROPERTY_PROBE_DONE");
}
