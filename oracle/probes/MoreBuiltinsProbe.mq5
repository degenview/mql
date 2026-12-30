// Original MT5 oracle probe: chart symbol/period and dropped-object helpers.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
void OnStart()
{
   g_file = FileOpen("more_builtins_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   W("ChartSymbol.zero", ChartSymbol(0));
   W("ChartSymbol.none", ChartSymbol());
   W("ChartSymbol.current", ChartSymbol(ChartID()));
   ResetLastError();
   W("ChartSymbol.bad", ChartSymbol(12345));
   W("ChartSymbol.bad.err", IntegerToString(GetLastError()));
   W("ChartPeriod.zero", IntegerToString(ChartPeriod(0)));
   W("ChartPeriod.none", IntegerToString(ChartPeriod()));
   W("ChartPeriod.current", IntegerToString(ChartPeriod(ChartID())));
   ResetLastError();
   W("ChartPeriod.bad", IntegerToString(ChartPeriod(12345)));
   W("ChartPeriod.bad.err", IntegerToString(GetLastError()));
   W("ChartWindowOnDropped", IntegerToString(ChartWindowOnDropped()));
   W("ChartXOnDropped", IntegerToString(ChartXOnDropped()));
   W("ChartYOnDropped", IntegerToString(ChartYOnDropped()));
   W("ChartPriceOnDropped", DoubleToString(ChartPriceOnDropped(), 8));
   W("ChartTimeOnDropped", IntegerToString((long)ChartTimeOnDropped()));
   FileClose(g_file);
   Print("MORE_BUILTINS_PROBE_DONE");
}
