// Original MT5 oracle script: ChartWindowFind lookup behavior for chart indicators.
int g_file = INVALID_HANDLE;
void W(const string key, const string value)
{
   if(g_file != INVALID_HANDLE)
      FileWriteString(g_file, key + "=" + value + "\r\n");
}
void Probe(const string key, const long chart, const string name)
{
   ResetLastError();
   int w = ChartWindowFind(chart, name);
   W(key, IntegerToString(w) + ",e=" + IntegerToString(GetLastError()));
}
void OnStart()
{
   g_file = FileOpen("chart_window_find_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   long cid = ChartID();
   int windows = (int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL);
   for(int w = windows - 1; w >= 0; w--)
      for(int i = (int)ChartIndicatorsTotal(cid, w) - 1; i >= 0; i--)
         ChartIndicatorDelete(cid, w, ChartIndicatorName(cid, w, i));
   int hNamed = iCustom(_Symbol, _Period, "ChartIndicatorNamed");
   int hSep = iCustom(_Symbol, _Period, "ChartIndicatorSepTwo");
   ResetLastError();
   W("add.named", IntegerToString(ChartIndicatorAdd(cid, 0, hNamed)) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   W("add.sep", IntegerToString(ChartIndicatorAdd(cid, 1, hSep)) + ",e=" + IntegerToString(GetLastError()));
   W("windows", IntegerToString((int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL)));
   Probe("find.named", cid, "Named Probe");
   Probe("find.sep.file", cid, "ChartIndicatorSepTwo");
   Probe("find.sep.short", cid, "Sep Two");
   Probe("find.missing", cid, "No Such");
   Probe("find.wrongchart", 99, "Named Probe");
   Probe("find.zerochart", 0, "Named Probe");
   Probe("find.empty", cid, "");
   ResetLastError();
   int none = ChartWindowFind();
   W("find.noargs", IntegerToString(none) + ",e=" + IntegerToString(GetLastError()));
   W("done", "1");
   FileClose(g_file);
   Print("CHART_WINDOW_FIND_PROBE_DONE");
}
