// Original MT5 oracle probe: indicator handle creation, CopyBuffer and release error states.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
void RI(const string key, const long v, const int e) { W(key, "v=" + IntegerToString(v) + ",e=" + IntegerToString(e)); }
void RB(const string key, const bool v, const int e) { W(key, "v=" + IntegerToString(v ? 1 : 0) + ",e=" + IntegerToString(e)); }
void Wait(const int ms) { Sleep(ms); }

int WaitCalculated(const int handle)
{
   int n = -1;
   for(int i = 0; i < 50; i++)
   {
      ResetLastError();
      n = BarsCalculated(handle);
      if(n > 0) break;
      Wait(100);
   }
   return n;
}

void OnStart()
{
   g_file = FileOpen("indicator_handle_errors_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   string sym = Symbol();
   ENUM_TIMEFRAMES per = Period();
   ENUM_TIMEFRAMES badper = (ENUM_TIMEFRAMES)12345;
   ENUM_TIMEFRAMES zero = (ENUM_TIMEFRAMES)0;

   ResetLastError();
   int ma = iMA(sym, per, 14, 0, MODE_SMA, PRICE_CLOSE);
   RB("create.ma.ok", ma >= 0, GetLastError());
   ResetLastError();
   int calc = WaitCalculated(ma);
   RB("ma.calculated", calc > 0, GetLastError());

   ResetLastError();
   int badsym = iMA("NOSUCHSYM", per, 14, 0, MODE_SMA, PRICE_CLOSE);
   RI("create.badsym", badsym, GetLastError());
   ResetLastError();
   int h_bad_period = iMA(sym, badper, 14, 0, MODE_SMA, PRICE_CLOSE);
   RI("create.badperiod", h_bad_period, GetLastError());
   ResetLastError();
   int per0 = iMA(sym, zero, 14, 0, MODE_SMA, PRICE_CLOSE);
   RI("create.period0", per0, GetLastError());
   ResetLastError();
   int ma0 = iMA(sym, per, 0, 0, MODE_SMA, PRICE_CLOSE);
   RI("create.maperiod0", ma0, GetLastError());
   ResetLastError();
   int maneg = iMA(sym, per, -5, 0, MODE_SMA, PRICE_CLOSE);
   RI("create.maperiodneg", maneg, GetLastError());
   ResetLastError();
   int rsi0 = iRSI(sym, per, 0, PRICE_CLOSE);
   RI("create.rsiperiod0", rsi0, GetLastError());
   ResetLastError();
   int inst = iCustom(sym, per, "NoSuchIndicator");
   RI("create.custom.missing", inst, GetLastError());
   ResetLastError();
   inst = iCustom("NOSUCHSYM", per, "NoSuchIndicator");
   RI("create.custom.badsym", inst, GetLastError());
   ResetLastError();
   inst = iCustom(sym, badper, "NoSuchIndicator");
   RI("create.custom.badperiod", inst, GetLastError());

   ResetLastError();
   int bc = BarsCalculated(-1);
   RI("bad.calc.neg1", bc, GetLastError());
   ResetLastError();
   bc = BarsCalculated(424242);
   RI("bad.calc.424242", bc, GetLastError());
   double buf[];
   ResetLastError();
   int n = CopyBuffer(-1, 0, 0, 1, buf);
   RI("bad.copy.neg1", n, GetLastError());
   ResetLastError();
   n = CopyBuffer(424242, 0, 0, 1, buf);
   RI("bad.copy.424242", n, GetLastError());
   ResetLastError();
   bool rel = IndicatorRelease(-1);
   RB("bad.release.neg1", rel, GetLastError());
   ResetLastError();
   rel = IndicatorRelease(424242);
   RB("bad.release.424242", rel, GetLastError());

   ResetLastError();
   n = CopyBuffer(ma, 0, 0, 2, buf);
   RI("copy.ok", n * 100 + ArraySize(buf), GetLastError());
   ResetLastError();
   n = CopyBuffer(ma, -1, 0, 1, buf);
   RI("copy.bufneg", n, GetLastError());
   ResetLastError();
   n = CopyBuffer(ma, 1, 0, 1, buf);
   RI("copy.buf1", n, GetLastError());
   ResetLastError();
   n = CopyBuffer(ma, 8, 0, 1, buf);
   RI("copy.buf8", n, GetLastError());
   ResetLastError();
   n = CopyBuffer(ma, 0, 0, 0, buf);
   RI("copy.count0", n, GetLastError());
   ResetLastError();
   n = CopyBuffer(ma, 0, 0, -1, buf);
   RI("copy.countneg", n, GetLastError());
   ResetLastError();
   n = CopyBuffer(ma, 0, -1, 1, buf);
   RI("copy.startneg", n, GetLastError());
   ResetLastError();
   n = CopyBuffer(ma, 0, 100000000, 2, buf);
   RI("copy.startbig", n, GetLastError());
   ResetLastError();
   n = CopyBuffer(ma, 0, 0, 1000000, buf);
   RB("copy.bigcount", n > 0, GetLastError());
   ResetLastError();
   n = CopyBuffer(ma, 0, D'2030.01.01 00:00', 2, buf);
   RI("copy.futuretime", n, GetLastError());

   ResetLastError();
   rel = IndicatorRelease(ma);
   RB("release.ok", rel, GetLastError());
   ResetLastError();
   rel = IndicatorRelease(ma);
   RB("release.again", rel, GetLastError());
   ResetLastError();
   bc = BarsCalculated(ma);
   RI("released.calc", bc, GetLastError());
   ResetLastError();
   n = CopyBuffer(ma, 0, 0, 1, buf);
   RI("released.copy", n, GetLastError());

   W("done", "1");
   FileClose(g_file);
   Print("INDICATOR_HANDLE_ERRORS_PROBE_DONE");
}
