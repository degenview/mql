// Original MT5 oracle probe: double/string/modifier defaults for freshly created objects.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }

string Esc(string text)
{
   StringReplace(text, "\\", "\\\\");
   StringReplace(text, "\r", "\\r");
   StringReplace(text, "\n", "\\n");
   StringReplace(text, "=", "\\e");
   return text;
}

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

void OnStart()
{
   g_file = FileOpen("chart_object_defaults_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) { Print("CHART_DEFAULTS_OPEN_FAILED ", GetLastError()); return; }

   int types[] = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
                  20, 21, 22, 23, 24, 25, 26, 31, 32, 100, 101, 102, 103, 104, 105, 106,
                  107, 108, 109, 110};
   int dprops[] = {9, 204, 1007, 1006, 1023, 1024};
   int sprops[] = {5, 6, 205, 206, 1001};
   for(int ti = 0; ti < ArraySize(types); ti++)
   {
      int type = types[ti];
      string name = "DF_" + IntegerToString(type);
      int points = CreateForType(name, type);
      if(points == 0)
         continue;

      for(int pi = 0; pi < ArraySize(dprops); pi++)
      {
         int prop = dprops[pi];
         int max_mod = 0;
         if(prop == 9) max_mod = 4;
         else if(prop == 204) max_mod = 10;
         else max_mod = 1;
         for(int mod = 0; mod <= max_mod; mod++)
         {
            ResetLastError();
            double v = ObjectGetDouble(0, name, (ENUM_OBJECT_PROPERTY_DOUBLE)prop, mod);
            int e = GetLastError();
            W("D." + IntegerToString(type) + "." + IntegerToString(prop) + "." + IntegerToString(mod),
              "e=" + IntegerToString(e) + ",v=" + DoubleToString(v, 12));
         }
      }

      for(int si = 0; si < ArraySize(sprops); si++)
      {
         int prop = sprops[si];
         int max_mod = (prop == 205) ? 10 : 1;
         for(int mod = 0; mod <= max_mod; mod++)
         {
            ResetLastError();
            string v = ObjectGetString(0, name, (ENUM_OBJECT_PROPERTY_STRING)prop, mod);
            int e = GetLastError();
            W("S." + IntegerToString(type) + "." + IntegerToString(prop) + "." + IntegerToString(mod),
              "e=" + IntegerToString(e) + ",v=" + Esc(v));
         }
      }

      for(int mod = 0; mod <= 4; mod++)
      {
         ResetLastError();
         long t = ObjectGetInteger(0, name, OBJPROP_TIME, mod);
         int e = GetLastError();
         W("I." + IntegerToString(type) + ".8." + IntegerToString(mod),
           "e=" + IntegerToString(e) + ",v=" + IntegerToString(t));
      }
      for(int prop = 200; prop <= 203; prop++)
      {
         int max_mod = (prop == 200) ? 2 : 10;
         for(int mod = 0; mod <= max_mod; mod++)
         {
            ResetLastError();
            long v = ObjectGetInteger(0, name, (ENUM_OBJECT_PROPERTY_INTEGER)prop, mod);
            int e = GetLastError();
            W("I." + IntegerToString(type) + "." + IntegerToString(prop) + "." + IntegerToString(mod),
              "e=" + IntegerToString(e) + ",v=" + IntegerToString(v));
         }
      }
      ObjectsDeleteAll(0, "DF_");
   }

   W("done", "1");
   FileClose(g_file);
   Print("CHART_OBJECT_DEFAULTS_PROBE_DONE");
}
