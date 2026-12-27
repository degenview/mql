// Original MT5 oracle probe: ObjectGetTimeByValue/ObjectGetValueByTime chart bar-grid contract.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
void WB(const string key, const bool value) { W(key, value ? "1" : "0"); }
void WI(const string key, const long value) { W(key, IntegerToString(value)); }
void WD(const string key, const double value) { W(key, DoubleToString(value, 12)); }
void QV(const string key, const string name, const datetime time, const int line)
{
   ResetLastError();
   double v = ObjectGetValueByTime(0, name, time, line);
   W(key, DoubleToString(v, 12) + " err=" + IntegerToString(GetLastError()));
}
void QT(const string key, const string name, const double value, const int line)
{
   ResetLastError();
   datetime t = ObjectGetTimeByValue(0, name, value, line);
   W(key, IntegerToString((long)t) + " err=" + IntegerToString(GetLastError()));
}
void OnStart()
{
   g_file = FileOpen("chart_interpolation_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   Sleep(10000);
   ObjectsDeleteAll(0, "IP_");
   datetime B0 = iTime(_Symbol, _Period, 20);
   datetime B1 = iTime(_Symbol, _Period, 10);
   datetime B2 = B0 + (B1 - B0) / 2;
   double P0 = 1.0700;
   double P1 = 1.0710;
   double D = P1 - P0;
   double PT = _Point;
   W("symbol", _Symbol);
   WI("period", _Period);
   WI("digits", _Digits);
   WI("b0", (long)B0);
   WI("b1", (long)B1);
   WI("b2", (long)B2);

   // --- trend on bar grid ---
   ObjectCreate(0, "IP_Trend", OBJ_TREND, 0, B0, P0, B1, P1);
   QV("trend.v.b0", "IP_Trend", B0, 0);
   QV("trend.v.900", "IP_Trend", B0 + 900, 0);
   QV("trend.v.1800", "IP_Trend", B0 + 1800, 0);
   QV("trend.v.3600", "IP_Trend", B0 + 3600, 0);
   QV("trend.v.18000", "IP_Trend", B0 + 18000, 0);
   QV("trend.v.b1", "IP_Trend", B1, 0);
   QV("trend.v.before", "IP_Trend", B0 - 1, 0);
   QV("trend.v.after", "IP_Trend", B1 + 1, 0);
   QT("trend.t.p0", "IP_Trend", P0, 0);
   QT("trend.t.0.05", "IP_Trend", P0 + D * 0.05, 0);
   QT("trend.t.0.14", "IP_Trend", P0 + D * 0.14, 0);
   QT("trend.t.0.15", "IP_Trend", P0 + D * 0.15, 0);
   QT("trend.t.0.25", "IP_Trend", P0 + D * 0.25, 0);
   QT("trend.t.0.50", "IP_Trend", P0 + D * 0.50, 0);
   QT("trend.t.0.75", "IP_Trend", P0 + D * 0.75, 0);
   QT("trend.t.0.85", "IP_Trend", P0 + D * 0.85, 0);
   QT("trend.t.0.90", "IP_Trend", P0 + D * 0.90, 0);
   QT("trend.t.0.95", "IP_Trend", P0 + D * 0.95, 0);
   QT("trend.t.p1", "IP_Trend", P1, 0);
   QT("trend.t.below", "IP_Trend", P0 - D * 0.1, 0);
   QT("trend.t.above", "IP_Trend", P1 + D * 0.1, 0);
   QT("trend.t.line1", "IP_Trend", P0 + D * 0.5, 1);
   QV("trend.v.line1", "IP_Trend", B2, 1);

   // one-sided rays
   ObjectSetInteger(0, "IP_Trend", OBJPROP_RAY_LEFT, true);
   ObjectSetInteger(0, "IP_Trend", OBJPROP_RAY_RIGHT, false);
   QV("rays.left.v.before", "IP_Trend", B0 - 3600, 0);
   QV("rays.left.v.after", "IP_Trend", B1 + 3600, 0);
   QT("rays.left.t.below", "IP_Trend", P0 - D * 0.2, 0);
   QT("rays.left.t.above", "IP_Trend", P1 + D * 0.2, 0);
   ObjectSetInteger(0, "IP_Trend", OBJPROP_RAY_LEFT, false);
   ObjectSetInteger(0, "IP_Trend", OBJPROP_RAY_RIGHT, true);
   QV("rays.right.v.before", "IP_Trend", B0 - 3600, 0);
   QV("rays.right.v.after", "IP_Trend", B1 + 3600, 0);
   QT("rays.right.t.below", "IP_Trend", P0 - D * 0.2, 0);
   QT("rays.right.t.above", "IP_Trend", P1 + D * 0.2, 0);
   ObjectSetInteger(0, "IP_Trend", OBJPROP_RAY_LEFT, false);
   ObjectSetInteger(0, "IP_Trend", OBJPROP_RAY_RIGHT, false);

   // price edge tolerance around anchors
   double pts[] = {-10.0, -8.0, -6.0, -5.0, -4.0, -3.0, -2.0, -1.0, 0.0};
   for(int i = 0; i < ArraySize(pts); i++)
      QT("edge.low." + IntegerToString((int)pts[i]), "IP_Trend", P0 + pts[i] * PT, 0);
   for(int i = 0; i < ArraySize(pts); i++)
      QT("edge.high." + IntegerToString((int)pts[i]), "IP_Trend", P1 + pts[i] * PT, 0);

   // --- unaligned anchors ---
   datetime U0 = B0 + 1000;
   datetime U1 = B0 + 38500;
   WI("u0", (long)U0);
   WI("u1", (long)U1);
   WI("ibarshift.u0", iBarShift(_Symbol, _Period, U0, false));
   WI("ibarshift.u1", iBarShift(_Symbol, _Period, U1, false));
   ObjectCreate(0, "IP_Un", OBJ_TREND, 0, U0, P0, U1, P1);
   QV("un.v.u0m1", "IP_Un", U0 - 1, 0);
   QV("un.v.u0", "IP_Un", U0, 0);
   QV("un.v.u0p1", "IP_Un", U0 + 1, 0);
   QV("un.v.b0", "IP_Un", B0, 0);
   QV("un.v.b0p3600", "IP_Un", B0 + 3600, 0);
   QV("un.v.b0p18000", "IP_Un", B0 + 18000, 0);
   QV("un.v.b1", "IP_Un", B1, 0);
   QV("un.v.u1m1", "IP_Un", U1 - 1, 0);
   QV("un.v.u1", "IP_Un", U1, 0);
   QV("un.v.u1p1", "IP_Un", U1 + 1, 0);
   QT("un.t.p0", "IP_Un", P0, 0);
   QT("un.t.0.01", "IP_Un", P0 + D * 0.01, 0);
   QT("un.t.0.05", "IP_Un", P0 + D * 0.05, 0);
   QT("un.t.0.10", "IP_Un", P0 + D * 0.10, 0);
   QT("un.t.0.25", "IP_Un", P0 + D * 0.25, 0);
   QT("un.t.0.50", "IP_Un", P0 + D * 0.50, 0);
   QT("un.t.0.75", "IP_Un", P0 + D * 0.75, 0);
   QT("un.t.0.90", "IP_Un", P0 + D * 0.90, 0);
   QT("un.t.p1", "IP_Un", P1, 0);

   // --- channel lines and two-point default ---
   ObjectCreate(0, "IP_Chan", OBJ_CHANNEL, 0, B0, P0, B1, P1, B2, P0 - 0.0020);
   QV("chan.v.b0.l0", "IP_Chan", B0, 0);
   QV("chan.v.b2.l0", "IP_Chan", B2, 0);
   QV("chan.v.b1.l0", "IP_Chan", B1, 0);
   QV("chan.v.b0.l1", "IP_Chan", B0, 1);
   QV("chan.v.b2.l1", "IP_Chan", B2, 1);
   QV("chan.v.b2p3600.l1", "IP_Chan", B2 + 3600, 1);
   QV("chan.v.b1.l1", "IP_Chan", B1, 1);
   QV("chan.v.b2p10h.l1", "IP_Chan", B2 + 36000, 1);
   QT("chan.t.p2.l1", "IP_Chan", P0 - 0.0020, 1);
   QT("chan.t.mid.l1", "IP_Chan", P0 - 0.0020 + D * 0.5, 1);
   QT("chan.t.end.l1", "IP_Chan", P0 - 0.0020 + D, 1);
   QT("chan.t.l2", "IP_Chan", P0 + D * 0.5, 2);
   QV("chan.v.l2", "IP_Chan", B2, 2);
   ObjectCreate(0, "IP_Chan2", OBJ_CHANNEL, 0, B0, P0, B1, P1);
   QV("chan2.v.b2.l1", "IP_Chan2", B2, 1);

   // --- Fibo line 0 works, its other line ids do not ---
   ObjectCreate(0, "IP_Fibo", OBJ_FIBO, 0, B0, P0, B1, P1);
   QV("fibo.v.b2.l0", "IP_Fibo", B2, 0);
   QT("fibo.t.mid.l0", "IP_Fibo", P0 + D * 0.5, 0);
   QV("fibo.v.b2.l1", "IP_Fibo", B2, 1);
   QT("fibo.t.mid.l1", "IP_Fibo", P0 + D * 0.5, 1);

   // --- flat, vertical, same-bar and unsupported objects ---
   ObjectCreate(0, "IP_Horiz", OBJ_TREND, 0, B0, 1.0705, B1, 1.0705);
   QV("horiz.v.b0", "IP_Horiz", B0, 0);
   QV("horiz.v.after", "IP_Horiz", B1 + 3600, 0);
   QT("horiz.t.exact", "IP_Horiz", 1.0705, 0);
   ObjectCreate(0, "IP_Vert", OBJ_TREND, 0, B0, P0, B0, P1);
   QV("vert.v.b0", "IP_Vert", B0, 0);
   QT("vert.t.mid", "IP_Vert", P0 + D * 0.5, 0);
   ObjectCreate(0, "IP_Tiny", OBJ_TREND, 0, B0, P0, B0 + 100, P0 + 0.0030);
   QT("tiny.t.1", "IP_Tiny", P0 + 0.0010, 0);
   QT("tiny.t.2", "IP_Tiny", P0 + 0.0020, 0);
   QV("tiny.v.50", "IP_Tiny", B0 + 50, 0);
   ObjectCreate(0, "IP_Rect", OBJ_RECTANGLE, 0, B0, P0, B1, P1);
   QV("rect.v.b2", "IP_Rect", B2, 0);
   QT("rect.t.mid", "IP_Rect", P0 + D * 0.5, 0);
   ObjectCreate(0, "IP_Tri", OBJ_TRIANGLE, 0, B0, P0, B2, P0 + D * 0.5, B1, P1);
   QV("tri.v.b2", "IP_Tri", B2, 0);
   QT("tri.t.mid", "IP_Tri", P0 + D * 0.25, 0);
   ObjectCreate(0, "IP_Ellipse", OBJ_ELLIPSE, 0, B0, P0, B1, P1);
   QV("ellipse.v.b2", "IP_Ellipse", B2, 0);
   QT("ellipse.t.mid", "IP_Ellipse", P0 + D * 0.5, 0);
   ObjectCreate(0, "IP_HLine", OBJ_HLINE, 0, 0, P0);
   QV("hline.v.b0", "IP_HLine", B0, 0);
   QT("hline.t.price", "IP_HLine", P0, 0);
   ObjectCreate(0, "IP_VLine", OBJ_VLINE, 0, B0, 0);
   QV("vline.v.b0", "IP_VLine", B0, 0);
   QT("vline.t.price", "IP_VLine", P0, 0);
   ObjectCreate(0, "IP_Text", OBJ_TEXT, 0, B0, P0);
   QV("text.v.b0", "IP_Text", B0, 0);
   QT("text.t.price", "IP_Text", P0, 0);

   // --- weekend gap: interpolation uses bar indices ---
   int gap_after = -1;
   for(int s = 0; s < 500; s++)
   {
      datetime tn = iTime(_Symbol, _Period, s);
      datetime to = iTime(_Symbol, _Period, s + 1);
      if(tn > 0 && to > 0 && tn - to > 3601)
      {
         gap_after = s;
         break;
      }
   }
   if(gap_after > 8)
   {
      datetime old_start = iTime(_Symbol, _Period, gap_after + 5);
      datetime old_end = iTime(_Symbol, _Period, gap_after - 5);
      datetime gap_new = iTime(_Symbol, _Period, gap_after);
      datetime gap_old = iTime(_Symbol, _Period, gap_after + 1);
      WI("gap.start", (long)old_start);
      WI("gap.end", (long)old_end);
      WI("gap.old", (long)gap_old);
      WI("gap.new", (long)gap_new);
      ObjectCreate(0, "IP_Gap", OBJ_TREND, 0, old_start, P0, old_end, P1);
      QV("gap.v.old", "IP_Gap", gap_old, 0);
      QV("gap.v.oldp3600", "IP_Gap", gap_old + 3600, 0);
      QV("gap.v.mid", "IP_Gap", (gap_old + gap_new) / 2, 0);
      QV("gap.v.new", "IP_Gap", gap_new, 0);
      QV("gap.v.end", "IP_Gap", old_end, 0);
      QT("gap.t.0.1", "IP_Gap", P0 + D * 0.1, 0);
      QT("gap.t.0.5", "IP_Gap", P0 + D * 0.5, 0);
      QT("gap.t.0.9", "IP_Gap", P0 + D * 0.9, 0);
   }

   // --- future anchor past current server time ---
   datetime now = TimeTradeServer();
   datetime future_bar = iTime(_Symbol, _Period, 0);
   datetime future_anchor = now + 10 * PeriodSeconds(_Period) + 1234;
   WI("future.now", (long)now);
   WI("future.newest", (long)future_bar);
   WI("future.anchor", (long)future_anchor);
   ObjectCreate(0, "IP_Future", OBJ_TREND, 0, B0, P0, future_anchor, P1);
   QV("future.v.now", "IP_Future", now, 0);
   QV("future.v.nowp3600", "IP_Future", now + 3600, 0);
   QV("future.v.anchor", "IP_Future", future_anchor, 0);
   QT("future.t.0.25", "IP_Future", P0 + D * 0.25, 0);
   QT("future.t.0.5", "IP_Future", P0 + D * 0.5, 0);
   QT("future.t.0.9", "IP_Future", P0 + D * 0.9, 0);
   QT("future.t.p1", "IP_Future", P1, 0);

   // --- missing object and wrong chart ---
   QT("missing.t", "IP_Missing", P0, 0);
   QV("missing.v", "IP_Missing", B0, 0);
   ResetLastError();
   datetime wt = ObjectGetTimeByValue(999, "IP_Trend", P0, 0);
   W("wrongchart.t", IntegerToString((long)wt) + " err=" + IntegerToString(GetLastError()));
   ResetLastError();
   double wv = ObjectGetValueByTime(999, "IP_Trend", B0, 0);
   W("wrongchart.v", DoubleToString(wv, 12) + " err=" + IntegerToString(GetLastError()));

   ObjectsDeleteAll(0, "IP_");
   FileClose(g_file);
   Print("CHART_INTERPOLATION_PROBE_DONE");
}
