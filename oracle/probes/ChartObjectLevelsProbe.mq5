// Original MT5 oracle probe: level-count and anchor-modifier setter behavior.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
void WC(const string key, const long value) { W(key, IntegerToString(value)); }

void OnStart()
{
   g_file = FileOpen("chart_object_levels_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;

   string name = "LV_Fibo";
   ObjectCreate(0, name, OBJ_FIBO, 0, D'2026.01.02 00:00', 1.07,
                D'2026.01.02 01:00', 1.071, D'2026.01.02 02:00', 1.072);
   ResetLastError();
   bool s3 = ObjectSetInteger(0, name, OBJPROP_LEVELS, 0, 3);
   int e_s3 = GetLastError();
   ResetLastError();
   long l3 = ObjectGetInteger(0, name, OBJPROP_LEVELS, 0);
   int e_l3 = GetLastError();
   W("levels.set3", "s=" + IntegerToString(s3 ? 1 : 0) + ",se=" + IntegerToString(e_s3) +
                    ",v=" + IntegerToString(l3) + ",e=" + IntegerToString(e_l3));
   for(int m = 0; m <= 9; m++)
   {
      ResetLastError();
      double v = ObjectGetDouble(0, name, OBJPROP_LEVELVALUE, m);
      int e = GetLastError();
      ResetLastError();
      string t = ObjectGetString(0, name, OBJPROP_LEVELTEXT, m);
      int et = GetLastError();
      W("levels.after3.m" + IntegerToString(m),
        "ve=" + IntegerToString(e) + ",v=" + DoubleToString(v, 12) +
        ",te=" + IntegerToString(et) + ",t=" + t);
   }

   // Invalid anchor modifiers on a one-anchor object.
   string line = "LV_VLine";
   ObjectCreate(0, line, OBJ_VLINE, 0, D'2026.01.02 00:00', 1.07);
   ResetLastError();
   bool st = ObjectSetInteger(0, line, OBJPROP_TIME, 1, D'2026.01.03 00:00');
   int se_t = GetLastError();
   ResetLastError();
   bool sp = ObjectSetDouble(0, line, OBJPROP_PRICE, 1, 2.0);
   int se_p = GetLastError();
   ResetLastError();
   long gt = ObjectGetInteger(0, line, OBJPROP_TIME, 0);
   int ge_t = GetLastError();
   ResetLastError();
   double gp = ObjectGetDouble(0, line, OBJPROP_PRICE, 0);
   int ge_p = GetLastError();
   W("invalidmod", "st=" + IntegerToString(st ? 1 : 0) + ",set=" + IntegerToString(se_t) +
                   ",sp=" + IntegerToString(sp ? 1 : 0) + ",sep=" + IntegerToString(se_p) +
                   ",gt=" + IntegerToString(gt) + ",get=" + IntegerToString(ge_t) +
                   ",gp=" + DoubleToString(gp, 12) + ",gep=" + IntegerToString(ge_p));

   // Invalid level modifier setter on a one-anchor object and on a Fibo.
   ResetLastError();
   bool sl = ObjectSetDouble(0, name, OBJPROP_LEVELVALUE, 20, 0.5);
   int se_l = GetLastError();
   ResetLastError();
   bool sl2 = ObjectSetString(0, name, OBJPROP_LEVELTEXT, 20, "x");
   int se_l2 = GetLastError();
   W("invalidlevel", "s=" + IntegerToString(sl ? 1 : 0) + ",se=" + IntegerToString(se_l) +
                     ",s2=" + IntegerToString(sl2 ? 1 : 0) + ",se2=" + IntegerToString(se_l2));

   W("done", "1");
   FileClose(g_file);
   Print("CHART_OBJECT_LEVELS_PROBE_DONE");
}
