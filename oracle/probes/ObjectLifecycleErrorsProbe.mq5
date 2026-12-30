// Original MT5 oracle probe: object lifecycle errors and last-error states.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
string Res(const bool ok, const int err) { return string(ok ? 1 : 0) + "," + IntegerToString(err); }

void OnStart()
{
   g_file = FileOpen("object_lifecycle_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) { Print("OBJECT_LIFECYCLE_OPEN_FAILED ", GetLastError()); return; }

   long cid = ChartID();
   long bad = 12345;
   datetime t0 = D'2026.01.02 00:00';
   datetime t1 = D'2026.01.02 01:00';

   ResetLastError();
   bool c1 = ObjectCreate(cid, "OL_Trend", OBJ_TREND, 0, t0, 1.07, t1, 1.08);
   W("create.ok", Res(c1, GetLastError()));
   ResetLastError();
   bool cdup = ObjectCreate(cid, "OL_Trend", OBJ_TREND, 0, t0, 1.07, t1, 1.08);
   W("create.dup", Res(cdup, GetLastError()));
   ResetLastError();
   bool cempty = ObjectCreate(cid, "", OBJ_HLINE, 0, 0, 1.0);
   W("create.empty", Res(cempty, GetLastError()));
   string longName = "";
   for(int i = 0; i < 64; i++) longName += "x";
   ResetLastError();
   bool clong = ObjectCreate(cid, longName, OBJ_HLINE, 0, 0, 1.0);
   W("create.long64", Res(clong, GetLastError()));
   string name63 = StringSubstr(longName, 0, 63);
   ResetLastError();
   bool c63 = ObjectCreate(cid, name63, OBJ_HLINE, 0, 0, 1.0);
   W("create.len63", Res(c63, GetLastError()));
   if(c63) ObjectDelete(cid, name63);
   ResetLastError();
   bool cbadchart = ObjectCreate(bad, "OL_BadChart", OBJ_TREND, 0, t0, 1.07, t1, 1.08);
   W("create.badchart", Res(cbadchart, GetLastError()));
   ResetLastError();
   bool cbadtype = ObjectCreate(cid, "OL_BadType", (ENUM_OBJECT)9999, 0, 0, 1.0);
   W("create.badtype", Res(cbadtype, GetLastError()));
   ResetLastError();
   bool cnegtype = ObjectCreate(cid, "OL_NegType", (ENUM_OBJECT)-1, 0, 0, 1.0);
   W("create.negtype", Res(cnegtype, GetLastError()));
   ResetLastError();
   bool cbadwin = ObjectCreate(cid, "OL_BadWin", OBJ_LABEL, 99, 0, 1.0);
   W("create.badwin", Res(cbadwin, GetLastError()));
   ResetLastError();
   bool cokwin = ObjectCreate(cid, "OL_GoodWin", OBJ_LABEL, 0, 0, 1.0);
   W("create.goodwin", Res(cokwin, GetLastError()));
   ResetLastError();
   bool ctrend = ObjectCreate(cid, "OL_Move", OBJ_TREND, 0, t0, 1.07, t1, 1.08);
   W("create.move", Res(ctrend, GetLastError()));
   ResetLastError();
   bool czero = ObjectCreate(0, "OL_Zero", OBJ_HLINE, 0, 0, 1.0);
   W("create.zerochart", Res(czero, GetLastError()));

   ResetLastError();
   int f1 = ObjectFind(cid, "OL_Trend");
   W("find.ok", IntegerToString(f1) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   int f2 = ObjectFind(cid, "OL_Missing");
   W("find.missing", IntegerToString(f2) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   int f3 = ObjectFind(bad, "OL_Trend");
   W("find.badchart", IntegerToString(f3) + "," + IntegerToString(GetLastError()));

   ResetLastError();
   bool d1 = ObjectDelete(cid, "OL_Trend");
   W("delete.ok", Res(d1, GetLastError()));
   ResetLastError();
   bool d2 = ObjectDelete(cid, "OL_Trend");
   W("delete.missing", Res(d2, GetLastError()));
   ResetLastError();
   bool d3 = ObjectDelete(bad, "OL_GoodWin");
   W("delete.badchart", Res(d3, GetLastError()));

   ResetLastError();
   bool m1 = ObjectMove(cid, "OL_Move", 0, t0 + 600, 1.09);
   W("move.ok0", Res(m1, GetLastError()));
   ResetLastError();
   bool m2 = ObjectMove(cid, "OL_Move", 1, t1 + 600, 1.10);
   W("move.ok1", Res(m2, GetLastError()));
   ResetLastError();
   bool m3 = ObjectMove(cid, "OL_Move", -1, t0, 1.0);
   W("move.neg", Res(m3, GetLastError()));
   ResetLastError();
   bool m4 = ObjectMove(cid, "OL_Move", 1025, t0, 1.0);
   W("move.1025", Res(m4, GetLastError()));
   ResetLastError();
   bool m5 = ObjectMove(cid, "OL_Missing", 0, t0, 1.0);
   W("move.missing", Res(m5, GetLastError()));
   ResetLastError();
   bool m6 = ObjectMove(bad, "OL_Move", 0, t0, 1.0);
   W("move.badchart", Res(m6, GetLastError()));

   ResetLastError();
   bool s1 = ObjectSetInteger(cid, "OL_Missing", OBJPROP_WIDTH, 1);
   W("setint.missing", Res(s1, GetLastError()));
   ResetLastError();
   bool s2 = ObjectSetInteger(bad, "OL_GoodWin", OBJPROP_WIDTH, 1);
   W("setint.badchart", Res(s2, GetLastError()));
   ResetLastError();
   bool s3 = ObjectSetDouble(cid, "OL_Missing", OBJPROP_PRICE, 0, 1.0);
   W("setdbl.missing", Res(s3, GetLastError()));
   ResetLastError();
   bool s4 = ObjectSetString(bad, "OL_GoodWin", OBJPROP_TEXT, "x");
   W("setstr.badchart", Res(s4, GetLastError()));

   ResetLastError();
   long g1 = ObjectGetInteger(cid, "OL_Missing", OBJPROP_WIDTH);
   W("getint.missing", IntegerToString(g1) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   double g2 = ObjectGetDouble(cid, "OL_Missing", OBJPROP_PRICE, 0);
   W("getdbl.missing", DoubleToString(g2, 8) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   string g3 = ObjectGetString(cid, "OL_Missing", OBJPROP_TEXT);
   W("getstr.missing", g3 + "," + IntegerToString(GetLastError()));
   ResetLastError();
   long g4 = ObjectGetInteger(bad, "OL_GoodWin", OBJPROP_WIDTH);
   W("getint.badchart", IntegerToString(g4) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   double g5 = ObjectGetDouble(bad, "OL_GoodWin", OBJPROP_PRICE, 0);
   W("getdbl.badchart", DoubleToString(g5, 8) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   string g6 = ObjectGetString(bad, "OL_GoodWin", OBJPROP_TEXT);
   W("getstr.badchart", g6 + "," + IntegerToString(GetLastError()));

   ResetLastError();
   string n0 = ObjectName(cid, 0);
   W("name.0", n0 + "," + IntegerToString(GetLastError()));
   ResetLastError();
   string n99 = ObjectName(cid, 99);
   W("name.99", n99 + "," + IntegerToString(GetLastError()));
   ResetLastError();
   string nneg = ObjectName(cid, -1);
   W("name.neg", nneg + "," + IntegerToString(GetLastError()));
   ResetLastError();
   string nbad = ObjectName(bad, 0);
   W("name.badchart", nbad + "," + IntegerToString(GetLastError()));
   ResetLastError();
   string nfil = ObjectName(cid, 0, -1, OBJ_TREND);
   W("name.filter", nfil + "," + IntegerToString(GetLastError()));

   ResetLastError();
   int t1n = ObjectsTotal(cid);
   W("total.ok", IntegerToString(t1n) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   int tbad = ObjectsTotal(bad);
   W("total.badchart", IntegerToString(tbad) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   int tfil = ObjectsTotal(cid, -1, OBJ_TREND);
   W("total.filter", IntegerToString(tfil) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   int tbadfil = ObjectsTotal(cid, -1, (ENUM_OBJECT)9999);
   W("total.badfilter", IntegerToString(tbadfil) + "," + IntegerToString(GetLastError()));

   ResetLastError();
   int delbad = ObjectsDeleteAll(bad, "OL_");
   W("delall.badchart", IntegerToString(delbad) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   int delnone = ObjectsDeleteAll(cid, "NOPE_");
   W("delall.none", IntegerToString(delnone) + "," + IntegerToString(GetLastError()));
   ResetLastError();
   int delall = ObjectsDeleteAll(cid, "OL_");
   W("delall.ok", IntegerToString(delall) + "," + IntegerToString(GetLastError()));

   W("done", "1");
   FileClose(g_file);
   Print("OBJECT_LIFECYCLE_PROBE_DONE");
}
