// Original MT5 oracle script: ChartIndicator* behavior on a live chart.
int g_file = INVALID_HANDLE;

void W(const string key, const string value)
{
   if(g_file != INVALID_HANDLE)
      FileWriteString(g_file, key + "=" + value + "\r\n");
}

void LogBool(const string key, const bool value)
{
   W(key, "s=" + IntegerToString(value ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
}

void DumpNames(const string key, const long chart, const int window)
{
   int total = ChartIndicatorsTotal(chart, window);
   int err = GetLastError();
   W(key + ".head", "n=" + IntegerToString(total) + ",e=" + IntegerToString(err));
   for(int i = 0; i < total && i < 12; i++)
   {
      ResetLastError();
      string name = ChartIndicatorName(chart, window, i);
      W(key + "." + IntegerToString(i), name + ",e=" + IntegerToString(GetLastError()));
   }
}

void LogGet(const string key, const long chart, const int window, const string name)
{
   ResetLastError();
   int handle = ChartIndicatorGet(chart, window, name);
   W(key, "h=" + IntegerToString(handle) + ",e=" + IntegerToString(GetLastError()));
}

void LogAdd(const string key, const long chart, const int window, const int handle)
{
   ResetLastError();
   bool ok = ChartIndicatorAdd(chart, window, handle);
   LogBool(key, ok);
}

void LogDelete(const string key, const long chart, const int window, const string name)
{
   ResetLastError();
   bool ok = ChartIndicatorDelete(chart, window, name);
   LogBool(key, ok);
}

void OnStart()
{
   g_file = FileOpen("chart_indicators_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;

   long cid = ChartID();
   W("chart.id", IntegerToString(cid));
   int windows = (int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL);
   W("chart.windows", IntegerToString(windows));

   // Clean indicators left from earlier runs.
   for(int w = windows - 1; w >= 0; w--)
   {
      for(int i = (int)ChartIndicatorsTotal(cid, w) - 1; i >= 0; i--)
      {
         string nm = ChartIndicatorName(cid, w, i);
         ResetLastError();
         bool deleted = ChartIndicatorDelete(cid, w, nm);
         W("clean." + IntegerToString(w) + "." + IntegerToString(i),
           nm + ",s=" + IntegerToString(deleted ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
      }
   }
   windows = (int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL);
   W("chart.windows.clean", IntegerToString(windows));
   ResetLastError();
   int total0 = ChartIndicatorsTotal(cid, 0);
   W("empty.total0", "n=" + IntegerToString(total0) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   string name0 = ChartIndicatorName(cid, 0, 0);
   W("empty.name0", "\"" + name0 + "\",e=" + IntegerToString(GetLastError()));
   LogGet("empty.get", cid, 0, "Missing");

   ResetLastError();
   int bad0 = ChartIndicatorsTotal(99, 0);
   W("bad.total.chart", "n=" + IntegerToString(bad0) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   int bad1 = ChartIndicatorsTotal(cid, 2);
   W("bad.total.window", "n=" + IntegerToString(bad1) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   int bad2 = ChartIndicatorsTotal(cid, -1);
   W("bad.total.negwindow", "n=" + IntegerToString(bad2) + ",e=" + IntegerToString(GetLastError()));

   int hWindow = iCustom(_Symbol, _Period, "ChartIndicatorWindow");
   W("handle.window", "h=" + IntegerToString(hWindow) + ",e=" + IntegerToString(GetLastError()));
   int hNamed = iCustom(_Symbol, _Period, "ChartIndicatorNamed");
   W("handle.named", "h=" + IntegerToString(hNamed) + ",e=" + IntegerToString(GetLastError()));
   int hNamed2 = iCustom(_Symbol, _Period, "ChartIndicatorNamed2");
   W("handle.named2", "h=" + IntegerToString(hNamed2) + ",e=" + IntegerToString(GetLastError()));
   int hSeparate = iCustom(_Symbol, _Period, "ChartIndicatorSeparate");
   W("handle.separate", "h=" + IntegerToString(hSeparate) + ",e=" + IntegerToString(GetLastError()));
   int hMa = iMA(_Symbol, _Period, 14, 0, MODE_SMA, PRICE_CLOSE);
   W("handle.ma", "h=" + IntegerToString(hMa) + ",e=" + IntegerToString(GetLastError()));
   int hMa2 = iMA(_Symbol, _Period, 21, 0, MODE_SMA, PRICE_CLOSE);
   W("handle.ma2", "h=" + IntegerToString(hMa2) + ",e=" + IntegerToString(GetLastError()));
   int hH4 = iCustom(_Symbol, PERIOD_H4, "ChartIndicatorWindow");
   W("handle.h4", "h=" + IntegerToString(hH4) + ",e=" + IntegerToString(GetLastError()));
   int hGbp = iMA("GBPUSD", _Period, 14, 0, MODE_SMA, PRICE_CLOSE);
   W("handle.gbp", "h=" + IntegerToString(hGbp) + ",e=" + IntegerToString(GetLastError()));

   LogAdd("bad.add.chart", 99, 0, hNamed);
   LogAdd("bad.add.window2", cid, 2, hNamed);
   LogAdd("bad.add.windowneg2", cid, -2, hNamed);
   LogAdd("bad.add.handle0", cid, 0, 0);
   LogAdd("bad.add.handleneg", cid, 0, -1);
   LogAdd("bad.add.handlehuge", cid, 0, 999999);

   LogAdd("add.named", cid, 0, hNamed);
   DumpNames("after.named", cid, 0);
   LogGet("get.named.exact", cid, 0, "Named Probe");
   LogGet("get.named.lower", cid, 0, "named probe");
   LogGet("get.named.partial", cid, 0, "Named");
   LogGet("get.named.missing", cid, 0, "No Such Probe");
   LogGet("get.named.wrongchart", 99, 0, "Named Probe");
   LogGet("get.named.window1", cid, 1, "Named Probe");

   LogAdd("add.named.again", cid, 0, hNamed);
   DumpNames("after.named.again", cid, 0);
   LogAdd("add.named2", cid, 0, hNamed2);
   DumpNames("after.named2", cid, 0);

   LogAdd("add.window", cid, 0, hWindow);
   DumpNames("after.window", cid, 0);
   LogAdd("add.ma", cid, 0, hMa);
   DumpNames("after.ma", cid, 0);
   LogAdd("add.ma2", cid, 0, hMa2);
   DumpNames("after.ma2", cid, 0);

   ResetLastError();
   string badNameIndex = ChartIndicatorName(cid, 0, 50);
   W("name.indexhigh", "\"" + badNameIndex + "\",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   string badNameNeg = ChartIndicatorName(cid, 0, -1);
   W("name.indexneg", "\"" + badNameNeg + "\",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   string badNameChart = ChartIndicatorName(99, 0, 0);
   W("name.badchart", "\"" + badNameChart + "\",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   string badNameWindow = ChartIndicatorName(cid, 1, 0);
   W("name.badwindow", "\"" + badNameWindow + "\",e=" + IntegerToString(GetLastError()));

   LogAdd("add.h4", cid, 0, hH4);
   DumpNames("after.h4", cid, 0);
   LogAdd("add.gbp", cid, 0, hGbp);
   DumpNames("after.gbp", cid, 0);

   LogDelete("delete.missing", cid, 0, "No Such Probe");
   LogDelete("delete.badchart", 99, 0, "Named Probe");
   LogDelete("delete.badwindow", cid, 1, "Named Probe");
   LogDelete("delete.lowercase", cid, 0, "named probe");
   DumpNames("after.delete.lowercase", cid, 0);
   LogDelete("delete.named", cid, 0, "Named Probe");
   DumpNames("after.delete.named", cid, 0);
   LogGet("get.named.afterdelete", cid, 0, "Named Probe");
   LogDelete("delete.ma", cid, 0, "Moving Average");
   DumpNames("after.delete.ma", cid, 0);
   LogDelete("delete.window", cid, 0, "ChartIndicatorWindow");
   DumpNames("after.delete.window", cid, 0);

   // Separate-window indicator placement attempts.
   LogAdd("sep.add0", cid, 0, hSeparate);
   W("sep.windows.afteradd0", IntegerToString((int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL)));
   DumpNames("sep.afteradd0.main", cid, 0);
   DumpNames("sep.afteradd0.win1", cid, 1);

   LogAdd("sep.add1", cid, 1, hSeparate);
   W("sep.windows.afteradd1", IntegerToString((int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL)));
   DumpNames("sep.afteradd1.main", cid, 0);
   DumpNames("sep.afteradd1.win1", cid, 1);
   LogGet("sep.get", cid, 1, "Separate Probe");

   LogAdd("sep.add_neg1", cid, -1, hSeparate);
   W("sep.windows.afteraddneg1", IntegerToString((int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL)));
   DumpNames("sep.afteraddneg1.main", cid, 0);
   DumpNames("sep.afteraddneg1.win1", cid, 1);

   LogDelete("sep.delete1", cid, 1, "Separate Probe");
   W("sep.windows.afterdelete1", IntegerToString((int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL)));
   DumpNames("sep.afterdelete1.main", cid, 0);
   DumpNames("sep.afterdelete1.win1", cid, 1);

   // Cleanup for later probes.
   windows = (int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL);
   for(int w = windows - 1; w >= 0; w--)
      for(int i = (int)ChartIndicatorsTotal(cid, w) - 1; i >= 0; i--)
         ChartIndicatorDelete(cid, w, ChartIndicatorName(cid, w, i));

   W("done", "1");
   FileClose(g_file);
   Print("CHART_INDICATORS_PROBE_DONE");
}
