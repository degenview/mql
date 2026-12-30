// Original MT5 oracle probe: follow-up on duplicate creation, long names, windows and moves.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
string Res(const bool ok, const int err) { return string(ok ? 1 : 0) + "," + IntegerToString(err); }

string MakeName(const string prefix, const int total)
{
   string name = prefix;
   while(StringLen(name) < total) name += "a";
   return name;
}

void OnStart()
{
   g_file = FileOpen("object_lifecycle_followup_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) { Print("OBJECT_FOLLOWUP_OPEN_FAILED ", GetLastError()); return; }

   long cid = ChartID();
   datetime t0 = D'2026.01.02 00:00';
   datetime t1 = D'2026.01.02 01:00';
   datetime t2 = D'2026.01.02 02:00';
   datetime t3 = D'2026.01.02 03:00';
   double p0 = 1.07, p1 = 1.08, p2 = 1.09, p3 = 1.10;

   // Duplicate creation.
   ObjectCreate(cid, "OL_Dup", OBJ_TREND, 0, t0, p0, t1, p1);
   ObjectSetInteger(cid, "OL_Dup", OBJPROP_COLOR, 0, 1234);
   ResetLastError();
   bool dup = ObjectCreate(cid, "OL_Dup", OBJ_TREND, 0, t2, p2, t3, p3);
   W("dup.same", Res(dup, GetLastError()));
   ResetLastError();
   long dup_type = ObjectGetInteger(cid, "OL_Dup", OBJPROP_TYPE, 0);
   int e_dup_type = GetLastError();
   ResetLastError();
   long dup_color = ObjectGetInteger(cid, "OL_Dup", OBJPROP_COLOR, 0);
   int e_dup_color = GetLastError();
   ResetLastError();
   long dup_t0 = ObjectGetInteger(cid, "OL_Dup", OBJPROP_TIME, 0);
   int e_dup_t0 = GetLastError();
   ResetLastError();
   long dup_t1 = ObjectGetInteger(cid, "OL_Dup", OBJPROP_TIME, 1);
   int e_dup_t1 = GetLastError();
   ResetLastError();
   double dup_p0 = ObjectGetDouble(cid, "OL_Dup", OBJPROP_PRICE, 0);
   int e_dup_p0 = GetLastError();
   ResetLastError();
   double dup_p1 = ObjectGetDouble(cid, "OL_Dup", OBJPROP_PRICE, 1);
   int e_dup_p1 = GetLastError();
   W("dup.read",
     "t=" + IntegerToString(dup_type) + "," + IntegerToString(e_dup_type) +
     ",c=" + IntegerToString(dup_color) + "," + IntegerToString(e_dup_color) +
     ",t0=" + IntegerToString(dup_t0) + "," + IntegerToString(e_dup_t0) +
     ",t1=" + IntegerToString(dup_t1) + "," + IntegerToString(e_dup_t1) +
     ",p0=" + DoubleToString(dup_p0, 8) + "," + IntegerToString(e_dup_p0) +
     ",p1=" + DoubleToString(dup_p1, 8) + "," + IntegerToString(e_dup_p1));

   // Duplicate with another type and anchors.
   ObjectCreate(cid, "OL_Dup2", OBJ_TREND, 0, t0, p0, t1, p1);
   ObjectSetInteger(cid, "OL_Dup2", OBJPROP_COLOR, 0, 1234);
   ResetLastError();
   bool dup2 = ObjectCreate(cid, "OL_Dup2", OBJ_RECTANGLE, 0, t2, p2, t3, p3);
   W("dup.type", Res(dup2, GetLastError()));
   ResetLastError();
   long dt2 = ObjectGetInteger(cid, "OL_Dup2", OBJPROP_TYPE, 0);
   int et2 = GetLastError();
   ResetLastError();
   long dc2 = ObjectGetInteger(cid, "OL_Dup2", OBJPROP_COLOR, 0);
   int ec2 = GetLastError();
   ResetLastError();
   double dp0 = ObjectGetDouble(cid, "OL_Dup2", OBJPROP_PRICE, 0);
   int ep0 = GetLastError();
   W("dup.type.read",
     "t=" + IntegerToString(dt2) + "," + IntegerToString(et2) +
     ",c=" + IntegerToString(dc2) + "," + IntegerToString(ec2) +
     ",p0=" + DoubleToString(dp0, 8) + "," + IntegerToString(ep0));

   // Name lengths.
   int lens[] = {63, 64, 65, 100, 127, 128, 200, 255, 256, 257, 512};
   for(int i = 0; i < ArraySize(lens); i++)
   {
      int len = lens[i];
      string name = MakeName("LN", len);
      ResetLastError();
      bool made = ObjectCreate(cid, name, OBJ_HLINE, 0, 0, 1.0);
      int ce = GetLastError();
      ResetLastError();
      int found = ObjectFind(cid, name);
      int fe = GetLastError();
      W("len." + IntegerToString(len),
        "c=" + IntegerToString(made ? 1 : 0) + "," + IntegerToString(ce) +
        ",f=" + IntegerToString(found) + "," + IntegerToString(fe));
      if(made) ObjectDelete(cid, name);
   }

   // Subwindow arguments.
   int wins[] = {-1, 0, 1, 99};
   for(int i = 0; i < ArraySize(wins); i++)
   {
      int win = wins[i];
      string name = "OL_Win_" + IntegerToString(win + 2);
      ResetLastError();
      bool made = ObjectCreate(cid, name, OBJ_LABEL, win, 0, 0.0);
      int ce = GetLastError();
      ResetLastError();
      int found = ObjectFind(cid, name);
      int fe = GetLastError();
      W("win." + IntegerToString(win),
        "c=" + IntegerToString(made ? 1 : 0) + "," + IntegerToString(ce) +
        ",f=" + IntegerToString(found) + "," + IntegerToString(fe));
   }

   // Move point indices.
   int idxs[] = {-1, 0, 1, 2, 5, 1000, 1024, 1025};
   for(int i = 0; i < ArraySize(idxs); i++)
   {
      int idx = idxs[i];
      string name = "OL_Mv_" + IntegerToString(idx + 2);
      ObjectCreate(cid, name, OBJ_TREND, 0, t0, p0, t1, p1);
      ResetLastError();
      bool moved = ObjectMove(cid, name, idx, t2, p2);
      int me = GetLastError();
      ResetLastError();
      long mt0 = ObjectGetInteger(cid, name, OBJPROP_TIME, 0);
      int et0 = GetLastError();
      ResetLastError();
      long mt1 = ObjectGetInteger(cid, name, OBJPROP_TIME, 1);
      int et1 = GetLastError();
      ResetLastError();
      double mp0 = ObjectGetDouble(cid, name, OBJPROP_PRICE, 0);
      int ep0 = GetLastError();
      ResetLastError();
      double mp1 = ObjectGetDouble(cid, name, OBJPROP_PRICE, 1);
      int ep1 = GetLastError();
      W("move." + IntegerToString(idx),
        "m=" + Res(moved, me) + ",t0=" + IntegerToString(mt0) + "," + IntegerToString(et0) +
        ",t1=" + IntegerToString(mt1) + "," + IntegerToString(et1) +
        ",p0=" + DoubleToString(mp0, 8) + "," + IntegerToString(ep0) +
        ",p1=" + DoubleToString(mp1, 8) + "," + IntegerToString(ep1));
   }

   W("done", "1");
   FileClose(g_file);
   Print("OBJECT_LIFECYCLE_FOLLOWUP_DONE");
}
