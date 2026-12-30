// Original MT5 oracle probe: volume constants and chart/text helper edge returns.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
void OnStart()
{
   g_file = FileOpen("final_details_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   W("VOLUME_TICK", IntegerToString(VOLUME_TICK));
   W("VOLUME_REAL", IntegerToString(VOLUME_REAL));
   uint w = 0, h = 0;
   bool ok = TextGetSize("Hello", w, h);
   W("TextGetSize.before", IntegerToString(ok) + "," + IntegerToString((long)w) + "," + IntegerToString((long)h));
   ok = TextSetFont("", 10, 0);
   W("TextSetFont.empty", IntegerToString(ok));
   ok = TextSetFont("Arial", 0, 0);
   W("TextSetFont.zero", IntegerToString(ok));
   ok = TextSetFont("Arial", 10, 0);
   W("TextSetFont.ok", IntegerToString(ok));
   ResetLastError();
   ok = TextGetSize("Hello", w, h);
   W("TextGetSize.after", IntegerToString(ok) + "," + IntegerToString((long)w) + "," + IntegerToString((long)h) + "," + IntegerToString(GetLastError()));
   int x = -1, y = -1;
   ResetLastError();
   ok = ChartTimePriceToXY(12345, 0, iTime(_Symbol, _Period, 1), iClose(_Symbol, _Period, 1), x, y);
   W("CTP.badchart", IntegerToString(ok) + "," + IntegerToString(x) + "," + IntegerToString(y) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   ok = ChartTimePriceToXY(0, 5, iTime(_Symbol, _Period, 1), iClose(_Symbol, _Period, 1), x, y);
   W("CTP.badwin", IntegerToString(ok) + "," + IntegerToString(x) + "," + IntegerToString(y) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   ok = ChartTimePriceToXY(0, 0, 0, 9999.0, x, y);
   W("CTP.badtime", IntegerToString(ok) + "," + IntegerToString(x) + "," + IntegerToString(y) + "," + IntegerToString(GetLastError()));
   int sub = -1;
   datetime tm = 0;
   double pr = 0.0;
   ResetLastError();
   ok = ChartXYToTimePrice(12345, 100, 100, sub, tm, pr);
   W("CXY.badchart", IntegerToString(ok) + "," + IntegerToString(sub) + "," + IntegerToString((long)tm) + "," + DoubleToString(pr, 8) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   ok = ChartXYToTimePrice(0, -1, 100, sub, tm, pr);
   W("CXY.badx", IntegerToString(ok) + "," + IntegerToString(sub) + "," + IntegerToString((long)tm) + "," + DoubleToString(pr, 8) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   ok = ChartSetSymbolPeriod(12345, _Symbol, _Period);
   W("CSSP.badchart", IntegerToString(ok) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   ok = ChartSetSymbolPeriod(0, "NOSUCHSYMBOLXYZ", _Period);
   W("CSSP.badsymbol", IntegerToString(ok) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   ok = ChartSetSymbolPeriod(0, _Symbol, PERIOD_H1);
   W("CSSP.same", IntegerToString(ok) + "," + IntegerToString(GetLastError()));
   FileClose(g_file);
   Print("FINAL_DETAILS_PROBE_DONE");
}
