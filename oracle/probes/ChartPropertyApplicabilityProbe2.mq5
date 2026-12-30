// Original MT5 oracle probe 2: property applicability for all declared object types and constants.
int g_file = INVALID_HANDLE;
void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }
void WC(const string key, const long value) { W(key, IntegerToString(value)); }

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
   g_file = FileOpen("chart_property_probe2.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) { Print("CHART_PROP2_OPEN_FAILED ", GetLastError()); return; }

   WC("const.OBJ_VLINE", OBJ_VLINE);
   WC("const.OBJ_HLINE", OBJ_HLINE);
   WC("const.OBJ_TREND", OBJ_TREND);
   WC("const.OBJ_TRENDBYANGLE", OBJ_TRENDBYANGLE);
   WC("const.OBJ_CYCLES", OBJ_CYCLES);
   WC("const.OBJ_CHANNEL", OBJ_CHANNEL);
   WC("const.OBJ_STDDEVCHANNEL", OBJ_STDDEVCHANNEL);
   WC("const.OBJ_REGRESSION", OBJ_REGRESSION);
   WC("const.OBJ_PITCHFORK", OBJ_PITCHFORK);
   WC("const.OBJ_GANNLINE", OBJ_GANNLINE);
   WC("const.OBJ_GANNFAN", OBJ_GANNFAN);
   WC("const.OBJ_GANNGRID", OBJ_GANNGRID);
   WC("const.OBJ_FIBO", OBJ_FIBO);
   WC("const.OBJ_FIBOTIMES", OBJ_FIBOTIMES);
   WC("const.OBJ_FIBOFAN", OBJ_FIBOFAN);
   WC("const.OBJ_FIBOARC", OBJ_FIBOARC);
   WC("const.OBJ_FIBOCHANNEL", OBJ_FIBOCHANNEL);
   WC("const.OBJ_EXPANSION", OBJ_EXPANSION);
   WC("const.OBJ_ELLIOTWAVE5", OBJ_ELLIOTWAVE5);
   WC("const.OBJ_ELLIOTWAVE3", OBJ_ELLIOTWAVE3);
   WC("const.OBJ_RECTANGLE", OBJ_RECTANGLE);
   WC("const.OBJ_TRIANGLE", OBJ_TRIANGLE);
   WC("const.OBJ_ELLIPSE", OBJ_ELLIPSE);
   WC("const.OBJ_ARROW_THUMB_UP", OBJ_ARROW_THUMB_UP);
   WC("const.OBJ_ARROW_THUMB_DOWN", OBJ_ARROW_THUMB_DOWN);
   WC("const.OBJ_ARROW_UP", OBJ_ARROW_UP);
   WC("const.OBJ_ARROW_DOWN", OBJ_ARROW_DOWN);
   WC("const.OBJ_ARROW", OBJ_ARROW);
   WC("const.OBJ_ARROW_BUY", OBJ_ARROW_BUY);
   WC("const.OBJ_ARROW_SELL", OBJ_ARROW_SELL);
   WC("const.OBJ_ARROWED_LINE", OBJ_ARROWED_LINE);
   WC("const.OBJ_TEXT", OBJ_TEXT);
   WC("const.OBJ_LABEL", OBJ_LABEL);
   WC("const.OBJ_BUTTON", OBJ_BUTTON);
   WC("const.OBJ_CHART", OBJ_CHART);
   WC("const.OBJ_BITMAP", OBJ_BITMAP);
   WC("const.OBJ_BITMAP_LABEL", OBJ_BITMAP_LABEL);
   WC("const.OBJ_EDIT", OBJ_EDIT);
   WC("const.OBJ_EVENT", OBJ_EVENT);
   WC("const.OBJ_RECTANGLE_LABEL", OBJ_RECTANGLE_LABEL);
   WC("const.OBJPROP_COLOR", OBJPROP_COLOR);
   WC("const.OBJPROP_STYLE", OBJPROP_STYLE);
   WC("const.OBJPROP_WIDTH", OBJPROP_WIDTH);
   WC("const.OBJPROP_BACK", OBJPROP_BACK);
   WC("const.OBJPROP_SELECTED", OBJPROP_SELECTED);
   WC("const.OBJPROP_NAME", OBJPROP_NAME);
   WC("const.OBJPROP_TEXT", OBJPROP_TEXT);
   WC("const.OBJPROP_TYPE", OBJPROP_TYPE);
   WC("const.OBJPROP_TIME", OBJPROP_TIME);
   WC("const.OBJPROP_PRICE", OBJPROP_PRICE);
   WC("const.OBJPROP_SELECTABLE", OBJPROP_SELECTABLE);
   WC("const.OBJPROP_TIMEFRAMES", OBJPROP_TIMEFRAMES);
   WC("const.OBJPROP_ARROWCODE", OBJPROP_ARROWCODE);
   WC("const.OBJPROP_LEVELS", OBJPROP_LEVELS);
   WC("const.OBJPROP_LEVELCOLOR", OBJPROP_LEVELCOLOR);
   WC("const.OBJPROP_LEVELSTYLE", OBJPROP_LEVELSTYLE);
   WC("const.OBJPROP_LEVELWIDTH", OBJPROP_LEVELWIDTH);
   WC("const.OBJPROP_LEVELVALUE", OBJPROP_LEVELVALUE);
   WC("const.OBJPROP_LEVELTEXT", OBJPROP_LEVELTEXT);
   WC("const.OBJPROP_TOOLTIP", OBJPROP_TOOLTIP);
   WC("const.OBJPROP_ZORDER", OBJPROP_ZORDER);
   WC("const.OBJPROP_HIDDEN", OBJPROP_HIDDEN);
   WC("const.OBJPROP_FONT", OBJPROP_FONT);
   WC("const.OBJPROP_FONTSIZE", OBJPROP_FONTSIZE);
   WC("const.OBJPROP_RAY_LEFT", OBJPROP_RAY_LEFT);
   WC("const.OBJPROP_RAY_RIGHT", OBJPROP_RAY_RIGHT);
   WC("const.OBJPROP_ANGLE", OBJPROP_ANGLE);
   WC("const.OBJPROP_ANCHOR", OBJPROP_ANCHOR);
   WC("const.OBJPROP_XDISTANCE", OBJPROP_XDISTANCE);
   WC("const.OBJPROP_YDISTANCE", OBJPROP_YDISTANCE);
   WC("const.OBJPROP_XSIZE", OBJPROP_XSIZE);
   WC("const.OBJPROP_YSIZE", OBJPROP_YSIZE);
   WC("const.OBJPROP_BGCOLOR", OBJPROP_BGCOLOR);
   WC("const.OBJPROP_CORNER", OBJPROP_CORNER);
   WC("const.OBJPROP_READONLY", OBJPROP_READONLY);
   WC("const.OBJPROP_BORDER_TYPE", OBJPROP_BORDER_TYPE);
   WC("const.OBJPROP_FILL", OBJPROP_FILL);
   WC("const.OBJPROP_RAY", OBJPROP_RAY);
   WC("const.OBJPROP_BORDER_COLOR", OBJPROP_BORDER_COLOR);

   int types[] = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
                  20, 21, 22, 23, 24, 25, 26, 31, 32, 100, 101, 102, 103, 104, 105, 106,
                  107, 108, 109, 110};
   int props[] = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 200, 201, 202, 203, 204, 205,
                  206, 207, 208, 1001, 1002, 1003, 1004, 1007, 1011, 1012, 1013, 1019,
                  1020, 1025, 1026, 1028, 1029, 1031, 1032, 1035};
   for(int ti = 0; ti < ArraySize(types); ti++)
   {
      int type = types[ti];
      string name = "CQ_" + IntegerToString(type);
      int points = CreateForType(name, type);
      W("create." + IntegerToString(type), IntegerToString(points));
      if(points == 0)
         continue;
      for(int pi = 0; pi < ArraySize(props); pi++)
      {
         int prop = props[pi];
         ResetLastError();
         long v = ObjectGetInteger(0, name, (ENUM_OBJECT_PROPERTY_INTEGER)prop, 0);
         int e = GetLastError();
         W("A." + IntegerToString(type) + "." + IntegerToString(prop),
           "e=" + IntegerToString(e) + ",v=" + IntegerToString(v));
      }
      ResetLastError();
      bool set_type = ObjectSetInteger(0, name, OBJPROP_TYPE, 0, type);
      int set_type_err = GetLastError();
      W("settype." + IntegerToString(type), "s=" + IntegerToString(set_type ? 1 : 0) + ",e=" + IntegerToString(set_type_err));
      ObjectsDeleteAll(0, "CQ_");
   }
   ObjectsDeleteAll(0, "CQ_");
   FileClose(g_file);
   Print("CHART_PROPERTY_PROBE2_DONE");
}
