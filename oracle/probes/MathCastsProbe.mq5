#property strict
void PutValue(int file, string key, double value)
{
   FileWrite(file, key + "=" + DoubleToString(value, 10));
}
void PutText(int file, string key, string value)
{
   FileWrite(file, key + "=" + value);
}
void OnStart()
{
   int file = FileOpen("math_casts.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(file == INVALID_HANDLE)
      return;
   PutValue(file, "pow_2_10", pow(2.0, 10.0));
   PutValue(file, "pow_9_half", pow(9.0, 0.5));
   PutValue(file, "log_e", log(MathExp(1.0)));
   PutValue(file, "log10_1000", log10(1000.0));
   PutValue(file, "exp_1", exp(1.0));
   PutValue(file, "sqrt_2", sqrt(2.0));
   PutValue(file, "sin_half_pi", sin(M_PI / 2.0));
   PutValue(file, "cos_0", cos(0.0));
   PutValue(file, "tan_quarter_pi", tan(M_PI / 4.0));
   PutValue(file, "asin_1", asin(1.0));
   PutValue(file, "acos_0", acos(0.0));
   PutValue(file, "atan_1", atan(1.0));
   PutValue(file, "atan2_1_m1", atan2(1.0, -1.0));
   PutValue(file, "matharctan2_1_m1", MathArctan2(1.0, -1.0));
   PutValue(file, "fabs_m3_5", fabs(-3.5));
   PutValue(file, "fmod_5_5_2", fmod(5.5, 2.0));
   PutValue(file, "fmod_m5_5_2", fmod(-5.5, 2.0));
   PutValue(file, "floor_m2_1", floor(-2.1));
   PutValue(file, "ceil_m2_1", ceil(-2.1));
   PutValue(file, "round_2_5", round(2.5));
   PutValue(file, "round_m2_5", round(-2.5));
   PutText(file, "cast_int_pos", IntegerToString(int(3.9)));
   PutText(file, "cast_int_neg", IntegerToString(int(-3.9)));
   PutText(file, "cast_string_int", string(42));
   PutText(file, "cast_string_double", string(1.25));
   PutText(file, "cast_c_string_double", (string)1.25);
   PutValue(file, "cast_double_div", double(7) / 2);
   PutText(file, "cast_bool", string(true));
   FileClose(file);
}
