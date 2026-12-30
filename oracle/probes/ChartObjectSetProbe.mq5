// Original MT5 oracle probe: object property set/get behaviour on fresh objects.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }

int CreateForType(const string name, const int type)
{
   datetime t0 = D'2026.01.02 00:00';
   datetime t1 = D'2026.01.02 01:00';
   datetime t2 = D'2026.01.02 02:00';
   double p0 = 1.0700, p1 = 1.0710, p2 = 1.0720;
   if(ObjectCreate(0, name, (ENUM_OBJECT)type, 0, t0, p0, t1, p1, t2, p2))
      return 3;
   ResetLastError();
   if(ObjectCreate(0, name, (ENUM_OBJECT)type, 0, t0, p0))
      return 1;
   return 0;
}

void SetInt(const int type, const int prop, const int mod, const long value)
{
   string name = "ST_" + IntegerToString(type) + "_" + IntegerToString(prop) + "_" + IntegerToString(mod);
   string key = "SI." + IntegerToString(type) + "." + IntegerToString(prop) + "." + IntegerToString(mod);
   if(CreateForType(name, type) == 0) { W(key, "create=0"); return; }
   ResetLastError();
   bool ok = ObjectSetInteger(0, name, (ENUM_OBJECT_PROPERTY_INTEGER)prop, mod, value);
   int se = GetLastError();
   ResetLastError();
   long v = ObjectGetInteger(0, name, (ENUM_OBJECT_PROPERTY_INTEGER)prop, mod);
   int e = GetLastError();
   W(key, "s=" + IntegerToString(ok ? 1 : 0) + ",se=" + IntegerToString(se) +
           ",e=" + IntegerToString(e) + ",v=" + IntegerToString(v));
   ObjectDelete(0, name);
}

void SetDouble(const int type, const int prop, const int mod, const double value)
{
   string name = "SD_" + IntegerToString(type) + "_" + IntegerToString(prop) + "_" + IntegerToString(mod);
   string key = "SD." + IntegerToString(type) + "." + IntegerToString(prop) + "." + IntegerToString(mod);
   if(CreateForType(name, type) == 0) { W(key, "create=0"); return; }
   ResetLastError();
   bool ok = ObjectSetDouble(0, name, (ENUM_OBJECT_PROPERTY_DOUBLE)prop, mod, value);
   int se = GetLastError();
   ResetLastError();
   double v = ObjectGetDouble(0, name, (ENUM_OBJECT_PROPERTY_DOUBLE)prop, mod);
   int e = GetLastError();
   W(key, "s=" + IntegerToString(ok ? 1 : 0) + ",se=" + IntegerToString(se) +
           ",e=" + IntegerToString(e) + ",v=" + DoubleToString(v, 12));
   ObjectDelete(0, name);
}

void SetString(const int type, const int prop, const int mod, const string value)
{
   string name = "SS_" + IntegerToString(type) + "_" + IntegerToString(prop) + "_" + IntegerToString(mod);
   string key = "SS." + IntegerToString(type) + "." + IntegerToString(prop) + "." + IntegerToString(mod);
   if(CreateForType(name, type) == 0) { W(key, "create=0"); return; }
   ResetLastError();
   bool ok = ObjectSetString(0, name, (ENUM_OBJECT_PROPERTY_STRING)prop, mod, value);
   int se = GetLastError();
   ResetLastError();
   string v = ObjectGetString(0, name, (ENUM_OBJECT_PROPERTY_STRING)prop, mod);
   int e = GetLastError();
   W(key, "s=" + IntegerToString(ok ? 1 : 0) + ",se=" + IntegerToString(se) +
           ",e=" + IntegerToString(e) + ",v=" + v);
   ObjectDelete(0, name);
}

void OnStart()
{
   g_file = FileOpen("chart_object_set_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) { Print("CHART_SET_OPEN_FAILED ", GetLastError()); return; }

   int types[] = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
                  20, 21, 22, 23, 24, 25, 26, 31, 32, 100, 101, 102, 103, 104, 105, 106,
                  107, 108, 109, 110};
   for(int ti = 0; ti < ArraySize(types); ti++)
   {
      int type = types[ti];
      SetInt(type, OBJPROP_COLOR, 0, 1234);
      SetInt(type, OBJPROP_LEVELS, 0, 3);
      SetInt(type, OBJPROP_LEVELCOLOR, 0, 777);
      SetInt(type, OBJPROP_LEVELSTYLE, 0, 5);
      SetInt(type, OBJPROP_LEVELWIDTH, 0, 4);
      SetInt(type, OBJPROP_ARROWCODE, 0, 7);
      SetInt(type, OBJPROP_XSIZE, 0, 77);
      SetInt(type, OBJPROP_FILL, 0, 1);
      SetInt(type, OBJPROP_RAY, 0, 0);
      SetInt(type, OBJPROP_RAY_LEFT, 0, 1);
      SetInt(type, OBJPROP_TYPE, 0, OBJ_TREND);
      SetDouble(type, OBJPROP_ANGLE, 0, 45.0);
      SetDouble(type, OBJPROP_LEVELVALUE, 0, 0.5);
      SetDouble(type, OBJPROP_PRICE, 0, 2.5);
      SetDouble(type, OBJPROP_SCALE, 0, 1.25);
      SetString(type, OBJPROP_TEXT, 0, "t");
      SetString(type, OBJPROP_FONT, 0, "Arial");
      SetString(type, OBJPROP_LEVELTEXT, 0, "lvl");
      SetString(type, OBJPROP_TOOLTIP, 0, "tip");
   }

   // Anchor property setter and ObjectMove interaction on a trend line.
   string name = "Anchor";
   if(CreateForType(name, OBJ_TREND) > 0)
   {
      ResetLastError();
      bool s_time = ObjectSetInteger(0, name, OBJPROP_TIME, 1, D'2026.01.03 05:00');
      int se_time = GetLastError();
      ResetLastError();
      bool s_price = ObjectSetDouble(0, name, OBJPROP_PRICE, 1, 2.25);
      int se_price = GetLastError();
      ResetLastError();
      long t0 = ObjectGetInteger(0, name, OBJPROP_TIME, 0);
      long t1 = ObjectGetInteger(0, name, OBJPROP_TIME, 1);
      int e_t = GetLastError();
      ResetLastError();
      double p0 = ObjectGetDouble(0, name, OBJPROP_PRICE, 0);
      double p1 = ObjectGetDouble(0, name, OBJPROP_PRICE, 1);
      int e_p = GetLastError();
      ObjectMove(0, name, 1, D'2026.01.04 06:00', 3.5);
      ResetLastError();
      long mt1 = ObjectGetInteger(0, name, OBJPROP_TIME, 1);
      int e_mt = GetLastError();
      ResetLastError();
      double mp1 = ObjectGetDouble(0, name, OBJPROP_PRICE, 1);
      int e_mp = GetLastError();
      W("anchor",
        "s=" + IntegerToString(s_time ? 1 : 0) + "," + IntegerToString(se_time) + "," +
        IntegerToString(s_price ? 1 : 0) + "," + IntegerToString(se_price) + "," +
        IntegerToString(t0) + "," + IntegerToString(t1) + "," + IntegerToString(e_t) + "," +
        DoubleToString(p0, 12) + "," + DoubleToString(p1, 12) + "," + IntegerToString(e_p) + "," +
        IntegerToString(mt1) + "," + IntegerToString(e_mt) + "," +
        DoubleToString(mp1, 12) + "," + IntegerToString(e_mp));
      ObjectDelete(0, name);
   }

   W("done", "1");
   FileClose(g_file);
   Print("CHART_OBJECT_SET_PROBE_DONE");
}
