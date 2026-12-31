// Original MT5 oracle script: separate-window names, window lifetime and built-in indicator names.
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
   ResetLastError();
   int total = ChartIndicatorsTotal(chart, window);
   int te = GetLastError();
   W(key + ".head", "n=" + IntegerToString(total) + ",e=" + IntegerToString(te));
   for(int i = 0; i < total && i < 8; i++)
   {
      ResetLastError();
      string name = ChartIndicatorName(chart, window, i);
      W(key + "." + IntegerToString(i), name + ",e=" + IntegerToString(GetLastError()));
   }
}
void LogGet(const string key, const long chart, const int window, const string name)
{
   ResetLastError();
   int h = ChartIndicatorGet(chart, window, name);
   W(key, "h=" + IntegerToString(h) + ",e=" + IntegerToString(GetLastError()));
}
void CleanAll(const long cid)
{
   int windows = (int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL);
   for(int w = windows - 1; w >= 0; w--)
      for(int i = (int)ChartIndicatorsTotal(cid, w) - 1; i >= 0; i--)
         ChartIndicatorDelete(cid, w, ChartIndicatorName(cid, w, i));
}
void OnStart()
{
   g_file = FileOpen("chart_indicators_probe2.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   long cid = ChartID();
   CleanAll(cid);
   W("windows.start", IntegerToString((int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL)));

   int hSep = iCustom(_Symbol, _Period, "ChartIndicatorSepTwo");
   int hControl = iCustom(_Symbol, _Period, "ChartIndicatorNamed");
   W("handle.sep", "h=" + IntegerToString(hSep) + ",e=" + IntegerToString(GetLastError()));
   W("handle.control", "h=" + IntegerToString(hControl) + ",e=" + IntegerToString(GetLastError()));

   ResetLastError();
   bool add1 = ChartIndicatorAdd(cid, 1, hSep);
   LogBool("sep2.add1", add1);
   W("sep2.windows", IntegerToString((int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL)));
   DumpNames("sep2.main", cid, 0);
   DumpNames("sep2.win1", cid, 1);
   LogGet("sep2.get.short", cid, 1, "Sep Two");
   LogGet("sep2.get.file", cid, 1, "ChartIndicatorSepTwo");
   ResetLastError();
   string win = ChartIndicatorName(cid, 1, 0);
   int we = GetLastError();
   W("sep2.name0", win + ",e=" + IntegerToString(we));
   ResetLastError();
   bool delShort = ChartIndicatorDelete(cid, 1, "Sep Two");
   LogBool("sep2.del.short", delShort);
   ResetLastError();
   bool delFile = ChartIndicatorDelete(cid, 1, "ChartIndicatorSepTwo");
   LogBool("sep2.del.file", delFile);
   W("sep2.windows.afterdel", IntegerToString((int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL)));
   DumpNames("sep2.win1.afterdel", cid, 1);

   CleanAll(cid);
   W("windows.clean", IntegerToString((int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL)));

   // Chart-window indicator added to a new subwindow.
   ResetLastError();
   bool addControl1 = ChartIndicatorAdd(cid, 1, hControl);
   LogBool("control.add1", addControl1);
   W("control.windows", IntegerToString((int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL)));
   DumpNames("control.main", cid, 0);
   DumpNames("control.win1", cid, 1);

   // ChartWindowFind with and without arguments in the separate-window state.
   ResetLastError();
   int wf0 = ChartWindowFind();
   W("windowfind.none", IntegerToString(wf0) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   int wf1 = ChartWindowFind(cid, "Named Probe");
   W("windowfind.named", IntegerToString(wf1) + ",e=" + IntegerToString(GetLastError()));
   CleanAll(cid);

   // Fresh separate indicator into new window for indices/errors.
   int hSep2 = iCustom(_Symbol, _Period, "ChartIndicatorSepTwo");
   ResetLastError();
   bool addSepAgain = ChartIndicatorAdd(cid, 1, hSep2);
   LogBool("sep3.add1", addSepAgain);
   W("sep3.windows", IntegerToString((int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL)));
   DumpNames("sep3.win1", cid, 1);
   ResetLastError();
   string nWin2 = ChartIndicatorName(cid, 2, 0);
   W("sep3.name.window2", "\"" + nWin2 + "\",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   int totWin2 = ChartIndicatorsTotal(cid, 2);
   W("sep3.total.window2", "n=" + IntegerToString(totWin2) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   int totWinNeg = ChartIndicatorsTotal(cid, -1);
   W("sep3.total.windowneg", "n=" + IntegerToString(totWinNeg) + ",e=" + IntegerToString(GetLastError()));
   ResetLastError();
   bool addOutOfRange = ChartIndicatorAdd(cid, 3, hControl);
   LogBool("sep3.add.window3", addOutOfRange);
   CleanAll(cid);
   W("windows.final", IntegerToString((int)ChartGetInteger(cid, CHART_WINDOWS_TOTAL)));

   {
      int h = iMA(_Symbol, _Period, 14, 2, MODE_EMA, PRICE_TYPICAL);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.ma", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.ma.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iRSI(_Symbol, _Period, 9, PRICE_MEDIAN);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.rsi", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.rsi.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iATR(_Symbol, _Period, 7);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.atr", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.atr.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iMACD(_Symbol, _Period, 5, 13, 4, PRICE_WEIGHTED);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.macd", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.macd.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iBands(_Symbol, _Period, 20, 3, 1.75, PRICE_OPEN);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.bands", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.bands.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iStochastic(_Symbol, _Period, 5, 3, 2, MODE_EMA, STO_LOWHIGH);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.stochastic", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.stochastic.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iADX(_Symbol, _Period, 11);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.adx", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.adx.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iWPR(_Symbol, _Period, 8);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.wpr", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.wpr.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iDeMarker(_Symbol, _Period, 6);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.demarker", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.demarker.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iCCI(_Symbol, _Period, 10, PRICE_LOW);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.cci", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.cci.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iStdDev(_Symbol, _Period, 15, 1, MODE_SMMA, PRICE_HIGH);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.stddev", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.stddev.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iMomentum(_Symbol, _Period, 12, PRICE_CLOSE);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.momentum", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.momentum.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iOBV(_Symbol, _Period, VOLUME_REAL);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.obv", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.obv.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iVolumes(_Symbol, _Period, VOLUME_REAL);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.volumes", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.volumes.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iSAR(_Symbol, _Period, 0.03, 0.25);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.sar", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.sar.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iEnvelopes(_Symbol, _Period, 16, 1, MODE_SMA, PRICE_CLOSE, 0.25);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.envelopes", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.envelopes.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iRVI(_Symbol, _Period, 9);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.rvi", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.rvi.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iMFI(_Symbol, _Period, 13, VOLUME_TICK);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.mfi", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.mfi.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iFractals(_Symbol, _Period);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.fractals", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.fractals.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iAlligator(_Symbol, _Period, 14, 7, 9, 6, 6, 2, MODE_EMA, PRICE_TYPICAL);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.alligator", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.alligator.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iAO(_Symbol, _Period);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.ao", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.ao.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iAC(_Symbol, _Period);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.ac", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.ac.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iGator(_Symbol, _Period, 14, 7, 9, 6, 6, 2, MODE_EMA, PRICE_TYPICAL);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.gator", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.gator.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iBWMFI(_Symbol, _Period, VOLUME_REAL);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.bwmfi", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.bwmfi.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iIchimoku(_Symbol, _Period, 8, 21, 44);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.ichimoku", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.ichimoku.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iOsMA(_Symbol, _Period, 6, 14, 5, PRICE_TYPICAL);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.osma", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.osma.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iForce(_Symbol, _Period, 10, MODE_LWMA, VOLUME_REAL);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.force", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.force.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iAD(_Symbol, _Period, VOLUME_REAL);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.ad", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.ad.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iBearsPower(_Symbol, _Period, 12);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.bearspower", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.bearspower.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iBullsPower(_Symbol, _Period, 12);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.bullspower", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.bullspower.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iChaikin(_Symbol, _Period, 4, 11, MODE_EMA, VOLUME_REAL);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.chaikin", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.chaikin.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
      int h = iVIDyA(_Symbol, _Period, 8, 11, PRICE_TYPICAL, VOLUME_REAL);
      ResetLastError();
      bool ok = ChartIndicatorAdd(0, 0, h);
      int ae = GetLastError();
      int total = ChartIndicatorsTotal(0, 0);
      ResetLastError();
      string nm = ChartIndicatorName(0, 0, total - 1);
      int ne = GetLastError();
      W("names.vidya", "n=" + IntegerToString(total) + ",name=" + nm + ",ae=" + IntegerToString(ae) + ",ne=" + IntegerToString(ne));
      ResetLastError();
      bool del = ok ? ChartIndicatorDelete(0, 0, nm) : false;
      W("names.vidya.del", "s=" + IntegerToString(del ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   CleanAll(cid);
   W("done", "1");
   FileClose(g_file);
   Print("CHART_INDICATORS_PROBE2_DONE");
}
