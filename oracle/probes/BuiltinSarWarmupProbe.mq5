// Original MT5 oracle probe: SAR first bars on a 30-bar custom-symbol history starting at
// EURUSD H1 bar offset 227 from the 600-bar warm-up window.
int GetSar(const int handle, const int count, double &out[])
{
   for(int tries = 0; tries < 150; tries++)
   {
      int n = CopyBuffer(handle, 0, 0, count, out);
      if(n == count) return n;
      Sleep(100);
   }
   return 0;
}
void OnStart()
{
   int f = FileOpen("builtin_sar_warmup_eurusd_h1.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(f == INVALID_HANDLE) return;
   string symbol = "DVWARMSAR";
   CustomSymbolDelete(symbol);
   bool created = CustomSymbolCreate(symbol, "DegenView");
   if(!created) { FileWriteString(f, "create failed\r\n"); FileClose(f); return; }
   CustomSymbolSetInteger(symbol, SYMBOL_DIGITS, 5);
   CustomSymbolSetDouble(symbol, SYMBOL_POINT, 0.00001);
   CustomSymbolSetDouble(symbol, SYMBOL_TRADE_TICK_SIZE, 0.00001);
   CustomSymbolSetDouble(symbol, SYMBOL_TRADE_CONTRACT_SIZE, 100000.0);
   SymbolSelect(symbol, true);
   MqlRates all[];
   int nr = CopyRates("EURUSD", PERIOD_H1, 1, 600, all);
   MqlRates src[];
   int count = 30;
   ArrayResize(src, count);
   for(int i = 0; i < count && 227 + i < nr; i++)
      src[i] = all[227 + i];
   int updated = CustomRatesUpdate(symbol, src, count);
   Sleep(1500);
   int h = iSAR(symbol, PERIOD_H1, 0.02, 0.2);
   double sar[];
   int got = GetSar(h, count, sar);
   MqlRates rates[];
   int nrates = CopyRates(symbol, PERIOD_H1, 0, count, rates);
   FileWriteString(f, "updated=" + IntegerToString(updated) + " handle=" + IntegerToString(h)
      + " sar=" + IntegerToString(got) + " rates=" + IntegerToString(nrates) + "\r\n");
   for(int i = 0; i < nrates && i < got; i++)
   {
      string line = IntegerToString(rates[i].time) + "," + DoubleToString(rates[i].open, 8)
         + "," + DoubleToString(rates[i].high, 8) + "," + DoubleToString(rates[i].low, 8)
         + "," + DoubleToString(rates[i].close, 8) + "," + DoubleToString(sar[i], 8);
      FileWriteString(f, line + "\r\n");
   }
   IndicatorRelease(h);
   FileClose(f);
   Print("SAR_WARMUP_PROBE_DONE");
}
