// Original MT5 oracle probe: stable regression/stddev channels, angle/arrow lines, future anchors.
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
double GV(const string name, const datetime time, const int line)
{
   return ObjectGetValueByTime(0, name, time, line);
}
void QD(const string key, const string name, const int prop, const int mod)
{
   ResetLastError();
   double v = ObjectGetDouble(0, name, (ENUM_OBJECT_PROPERTY_DOUBLE)prop, mod);
   W(key, DoubleToString(v, 12) + " err=" + IntegerToString(GetLastError()));
}
void Settle(const string name, const datetime mid)
{
   ChartRedraw(0);
   Sleep(120);
   for(int pass = 0; pass < 3; pass++)
   {
      for(int line = 0; line <= 2; line++)
         ObjectGetValueByTime(0, name, mid, line);
   }
   ChartRedraw(0);
   Sleep(120);
}
void QueryChannel(const string prefix, const string name, const datetime t0, const datetime t1,
                  const datetime s0, const datetime sm, const datetime s1,
                  const datetime before, const datetime after)
{
   QV(prefix + ".v.before", name, before, 0);
   QV(prefix + ".v.after", name, after, 0);
   for(int line = 0; line <= 3; line++)
   {
      string l = ".l" + IntegerToString(line);
      QV(prefix + l + ".s0", name, s0, line);
      QV(prefix + l + ".sm", name, sm, line);
      QV(prefix + l + ".s1", name, s1, line);
      QV(prefix + l + ".t0", name, t0, line);
      QV(prefix + l + ".t1", name, t1, line);
   }
   for(int line = 0; line <= 2; line++)
   {
      string l = ".l" + IntegerToString(line);
      double a = GV(name, s0, line);
      double b = GV(name, s1, line);
      QT(prefix + l + ".t.a", name, a, line);
      QT(prefix + l + ".t.a25", name, a + (b - a) * 0.25, line);
      QT(prefix + l + ".t.mid", name, (a + b) * 0.5, line);
      QT(prefix + l + ".t.b", name, b, line);
      QT(prefix + l + ".t.below", name, (a < b ? a : b) - 0.0010, line);
      QT(prefix + l + ".t.above", name, (a < b ? b : a) + 0.0010, line);
   }
}
void OnStart()
{
   g_file = FileOpen("chart_lines_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   Sleep(5000);
   ObjectsDeleteAll(0, "IL_");
   W("symbol", _Symbol);
   WI("period", _Period);
   WI("digits", _Digits);
   WI("const.trendbyangle", (long)OBJ_TRENDBYANGLE);
   WI("const.arrowedline", (long)OBJ_ARROWED_LINE);
   WI("const.angle", (long)OBJPROP_ANGLE);
   WI("const.regression", (long)OBJ_REGRESSION);
   WI("const.stddevchannel", (long)OBJ_STDDEVCHANNEL);
   WI("chart.width", ChartGetInteger(0, (ENUM_CHART_PROPERTY_INTEGER)CHART_WIDTH_IN_PIXELS));
   WI("chart.height", ChartGetInteger(0, (ENUM_CHART_PROPERTY_INTEGER)CHART_HEIGHT_IN_PIXELS));
   WI("chart.visiblebars", ChartGetInteger(0, (ENUM_CHART_PROPERTY_INTEGER)CHART_VISIBLE_BARS));
   WI("chart.scale", ChartGetInteger(0, (ENUM_CHART_PROPERTY_INTEGER)CHART_SCALE));
   int x0 = 0, y0 = 0, x1 = 0, y1 = 0;
   ChartTimePriceToXY(0, 0, iTime(_Symbol, _Period, 20), 1.0680, x0, y0);
   ChartTimePriceToXY(0, 0, iTime(_Symbol, _Period, 20), 1.0690, x1, y1);
   W("chart.xy", IntegerToString(y0) + "," + IntegerToString(y1));

   datetime S30 = iTime(_Symbol, _Period, 30);
   datetime S25 = iTime(_Symbol, _Period, 25);
   datetime S24 = iTime(_Symbol, _Period, 24);
   datetime S20 = iTime(_Symbol, _Period, 20);
   datetime S19 = iTime(_Symbol, _Period, 19);
   datetime S15 = iTime(_Symbol, _Period, 15);
   datetime S14 = iTime(_Symbol, _Period, 14);
   datetime S10 = iTime(_Symbol, _Period, 10);
   datetime NEWEST = iTime(_Symbol, _Period, 0);
   datetime NOW = TimeTradeServer();
   WI("t.s30", (long)S30);
   WI("t.s25", (long)S25);
   WI("t.s20", (long)S20);
   WI("t.s15", (long)S15);
   WI("t.s10", (long)S10);
   WI("t.newest", (long)NEWEST);
   WI("t.now", (long)NOW);
   WI("bars", Bars(_Symbol, _Period));
   for(int shift = 34; shift >= 6; shift--)
   {
      string row = IntegerToString((long)iTime(_Symbol, _Period, shift))
         + "|" + DoubleToString(iOpen(_Symbol, _Period, shift), 8)
         + "|" + DoubleToString(iHigh(_Symbol, _Period, shift), 8)
         + "|" + DoubleToString(iLow(_Symbol, _Period, shift), 8)
         + "|" + DoubleToString(iClose(_Symbol, _Period, shift), 8);
      W("bar." + IntegerToString(shift), row);
   }
   double P0 = 1.0700;
   double P1 = 1.0710;

   // Regression and standard-deviation channels, main and edge ranges.
   WB("r.create", ObjectCreate(0, "IL_R", OBJ_REGRESSION, 0, S30, P0, S10, P1));
   WB("s.create", ObjectCreate(0, "IL_S", OBJ_STDDEVCHANNEL, 0, S30, P0, S10, P1));
   Settle("IL_R", S20);
   Settle("IL_S", S20);
   QueryChannel("R", "IL_R", S30, S10, S30, S20, S10, S30 - 1, S10 + 1);
   QueryChannel("S", "IL_S", S30, S10, S30, S20, S10, S30 - 1, S10 + 1);
   QV("R.v.s30.repeat", "IL_R", S30, 0);
   QV("R.v.s20.repeat", "IL_R", S20, 1);
   QV("S.v.s20.repeat", "IL_S", S20, 1);

   WB("rev.create", ObjectCreate(0, "IL_REV", OBJ_REGRESSION, 0, S15, P0, S25, P1));
   Settle("IL_REV", S20);
   QV("REV.l0.s25", "IL_REV", S25, 0);
   QV("REV.l0.s20", "IL_REV", S20, 0);
   QV("REV.l0.s15", "IL_REV", S15, 0);
   QV("REV.l1.s25", "IL_REV", S25, 1);
   QV("REV.l1.s20", "IL_REV", S20, 1);
   QV("REV.l1.s15", "IL_REV", S15, 1);
   QV("REV.l2.s25", "IL_REV", S25, 2);
   QV("REV.l2.s20", "IL_REV", S20, 2);
   QV("REV.l2.s15", "IL_REV", S15, 2);
   QV("REV.l0.s26", "IL_REV", S25 + 3600, 0);
   QV("REV.l0.s14", "IL_REV", S15 - 3600, 0);
   QT("REV.l0.t.a", "IL_REV", GV("IL_REV", S25, 0), 0);
   QT("REV.l0.t.b", "IL_REV", GV("IL_REV", S15, 0), 0);
   QT("REV.l0.t.mid", "IL_REV", (GV("IL_REV", S25, 0) + GV("IL_REV", S15, 0)) * 0.5, 0);

   datetime U0 = S25 + 1000;
   datetime U1 = S15 + 2500;
   WB("un.create", ObjectCreate(0, "IL_UN", OBJ_REGRESSION, 0, U0, P0, U1, P1));
   Settle("IL_UN", S20);
   QV("UN.l0.before", "IL_UN", U0 - 1, 0);
   QV("UN.l0.u0", "IL_UN", U0, 0);
   QV("UN.l0.u0p1", "IL_UN", U0 + 1, 0);
   QV("UN.l0.s25", "IL_UN", S25, 0);
   QV("UN.l0.s24", "IL_UN", S24, 0);
   QV("UN.l0.s20", "IL_UN", S20, 0);
   QV("UN.l0.s15", "IL_UN", S15, 0);
   QV("UN.l0.s14", "IL_UN", S14, 0);
   QV("UN.l0.u1m1", "IL_UN", U1 - 1, 0);
   QV("UN.l0.u1", "IL_UN", U1, 0);
   QV("UN.l0.after", "IL_UN", U1 + 1, 0);
   QV("UN.l1.u0", "IL_UN", U0, 1);
   QV("UN.l1.s20", "IL_UN", S20, 1);
   QV("UN.l1.u1", "IL_UN", U1, 1);
   QV("UN.l2.u0", "IL_UN", U0, 2);
   QV("UN.l2.s20", "IL_UN", S20, 2);
   QV("UN.l2.u1", "IL_UN", U1, 2);
   QT("UN.l0.t.u0", "IL_UN", GV("IL_UN", U0, 0), 0);
   QT("UN.l0.t.s25", "IL_UN", GV("IL_UN", S25, 0), 0);
   QT("UN.l0.t.s20", "IL_UN", GV("IL_UN", S20, 0), 0);
   QT("UN.l0.t.s15", "IL_UN", GV("IL_UN", S15, 0), 0);
   QT("UN.l0.t.u1", "IL_UN", GV("IL_UN", U1, 0), 0);

   WB("one.create", ObjectCreate(0, "IL_ONE", OBJ_REGRESSION, 0, S20, P0, S20, P1));
   Settle("IL_ONE", S20);
   QV("ONE.l0.s20", "IL_ONE", S20, 0);
   QV("ONE.l1.s20", "IL_ONE", S20, 1);
   QV("ONE.l2.s20", "IL_ONE", S20, 2);
   QV("ONE.l0.s19", "IL_ONE", S19, 0);
   QT("ONE.l0.t", "IL_ONE", 1.0680, 0);

   WB("two.create", ObjectCreate(0, "IL_TWO", OBJ_REGRESSION, 0, S20, P0, S19, P1));
   Settle("IL_TWO", S20);
   QV("TWO.l0.s20", "IL_TWO", S20, 0);
   QV("TWO.l0.s19", "IL_TWO", S19, 0);
   QV("TWO.l1.s20", "IL_TWO", S20, 1);
   QV("TWO.l1.s19", "IL_TWO", S19, 1);
   QV("TWO.l2.s20", "IL_TWO", S20, 2);
   QV("TWO.l2.s19", "IL_TWO", S19, 2);
   WB("twoS.create", ObjectCreate(0, "IL_TWOS", OBJ_STDDEVCHANNEL, 0, S20, P0, S19, P1));
   Settle("IL_TWOS", S20);
   QV("TWOS.l0.s20", "IL_TWOS", S20, 0);
   QV("TWOS.l0.s19", "IL_TWOS", S19, 0);
   QV("TWOS.l1.s20", "IL_TWOS", S20, 1);
   QV("TWOS.l1.s19", "IL_TWOS", S19, 1);
   QV("TWOS.l2.s20", "IL_TWOS", S20, 2);
   QV("TWOS.l2.s19", "IL_TWOS", S19, 2);

   // Trend by angle: one anchor has no queryable geometry; two anchors behave as a line.
   WB("ta1.create", ObjectCreate(0, "IL_TA1", OBJ_TRENDBYANGLE, 0, S20, P0));
   WB("ta2.create", ObjectCreate(0, "IL_TA2", OBJ_TRENDBYANGLE, 0, S20, P0, S10, P1));
   Settle("IL_TA1", S20);
   Settle("IL_TA2", S20);
   QD("TA1.angle.default", "IL_TA1", OBJPROP_ANGLE, 0);
   QV("TA1.l0.s20", "IL_TA1", S20, 0);
   QV("TA1.l0.s20p1", "IL_TA1", S20 + 3600, 0);
   QT("TA1.t.p0", "IL_TA1", P0, 0);
   double angles[] = {-45.0, 360.0, 450.0, 720.0, -90.0};
   for(int i = 0; i < ArraySize(angles); i++)
   {
      string k = IntegerToString((int)angles[i]);
      WB("TA2.setang." + k, ObjectSetDouble(0, "IL_TA2", OBJPROP_ANGLE, angles[i]));
      QD("TA2.ang." + k, "IL_TA2", OBJPROP_ANGLE, 0);
      QV("TA2.v.s20." + k, "IL_TA2", S20, 0);
      QV("TA2.v.s20p3600." + k, "IL_TA2", S20 + 3600, 0);
   }
   WB("TA1.setang.neg", ObjectSetDouble(0, "IL_TA1", OBJPROP_ANGLE, -45.0));
   QD("TA1.angle.neg", "IL_TA1", OBJPROP_ANGLE, 0);
   QV("TA1.l0.neg", "IL_TA1", S20 + 3600, 0);
   QV("TA2.l0.s20", "IL_TA2", S20, 0);
   QV("TA2.l0.s20p3600", "IL_TA2", S20 + 3600, 0);
   QV("TA2.l0.s10", "IL_TA2", S10, 0);
   QV("TA2.l0.before", "IL_TA2", S20 - 3600, 0);
   QV("TA2.l0.after", "IL_TA2", S10 + 3600, 0);
   QV("TA2.l1.s20", "IL_TA2", S20, 1);
   WB("TA2.rayleft.set", ObjectSetInteger(0, "IL_TA2", OBJPROP_RAY_LEFT, true));
   WB("TA2.rayright.set", ObjectSetInteger(0, "IL_TA2", OBJPROP_RAY_RIGHT, true));
   QV("TA2.ray.before", "IL_TA2", S20 - 3600, 0);
   QV("TA2.ray.after", "IL_TA2", S10 + 3600, 0);
   ObjectMove(0, "IL_TA2", 1, S10, P0 + 0.0020);
   QV("TA2.moved.s10", "IL_TA2", S10, 0);
   QV("TA2.moved.s15", "IL_TA2", S15, 0);

   // Arrowed line: plain two-anchor line, rays ignored.
   WB("al.create", ObjectCreate(0, "IL_AL", OBJ_ARROWED_LINE, 0, S20, P0, S10, P1));
   Settle("IL_AL", S20);
   QV("AL.l0.before", "IL_AL", S20 - 3600, 0);
   QV("AL.l0.s20", "IL_AL", S20, 0);
   QV("AL.l0.s20p3600", "IL_AL", S20 + 3600, 0);
   QV("AL.l0.s15", "IL_AL", S15, 0);
   QV("AL.l0.s10", "IL_AL", S10, 0);
   QV("AL.l0.after", "IL_AL", S10 + 3600, 0);
   QV("AL.l1.s15", "IL_AL", S15, 1);
   QT("AL.t.p0", "IL_AL", P0, 0);
   QT("AL.t.mid", "IL_AL", P0 + 0.0005, 0);
   QT("AL.t.p1", "IL_AL", P1, 0);
   QT("AL.t.below", "IL_AL", P0 - 0.0010, 0);
   QT("AL.t.above", "IL_AL", P1 + 0.0010, 0);
   WB("AL.rayleft.set", ObjectSetInteger(0, "IL_AL", OBJPROP_RAY_LEFT, true));
   WB("AL.rayright.set", ObjectSetInteger(0, "IL_AL", OBJPROP_RAY_RIGHT, true));
   QV("AL.ray.before", "IL_AL", S20 - 3600, 0);
   QV("AL.ray.after", "IL_AL", S10 + 3600, 0);
   QT("AL.ray.below", "IL_AL", P0 - 0.0010, 0);
   QT("AL.ray.above", "IL_AL", P1 + 0.0010, 0);
   QD("AL.angle", "IL_AL", OBJPROP_ANGLE, 0);

   // Future anchors: whole hour versus fractional.
   datetime F1 = NEWEST + 10 * 3600;
   datetime F2 = NEWEST + 10 * 3600 + 1234;
   datetime F3 = NOW + 10 * 3600 + 1234;
   ObjectCreate(0, "IL_F1", OBJ_TREND, 0, S20, P0, F1, P1);
   ObjectCreate(0, "IL_F2", OBJ_TREND, 0, S20, P0, F2, P1);
   ObjectCreate(0, "IL_F3", OBJ_TREND, 0, S20, P0, F3, P1);
   WI("F.f1", (long)F1);
   WI("F.f2", (long)F2);
   WI("F.f3", (long)F3);
   QV("F1.v.newest", "IL_F1", NEWEST, 0);
   QV("F1.v.newp1", "IL_F1", NEWEST + 3600, 0);
   QV("F1.v.newp10", "IL_F1", F1, 0);
   QV("F1.v.newp11", "IL_F1", F1 + 3600, 0);
   QT("F1.t.mid", "IL_F1", P0 + 0.0005, 0);
   QT("F1.t.p1", "IL_F1", P1, 0);
   QV("F2.v.newest", "IL_F2", NEWEST, 0);
   QV("F2.v.newp10", "IL_F2", NEWEST + 10 * 3600, 0);
   QV("F2.v.anchor", "IL_F2", F2, 0);
   QT("F2.t.mid", "IL_F2", P0 + 0.0005, 0);
   QT("F2.t.p1", "IL_F2", P1, 0);
   QV("F3.v.now", "IL_F3", NOW, 0);
   QV("F3.v.nowp1", "IL_F3", NOW + 1, 0);
   QV("F3.v.nowp1h", "IL_F3", NOW + 3600, 0);
   QV("F3.v.anchor", "IL_F3", F3, 0);
   QT("F3.t.mid", "IL_F3", P0 + 0.0005, 0);

   ObjectsDeleteAll(0, "IL_");
   FileClose(g_file);
   Print("CHART_LINES_PROBE_DONE");
}
