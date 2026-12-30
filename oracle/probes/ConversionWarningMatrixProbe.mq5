// Original MetaEditor probe: variable narrowing warnings for every numeric-like type pair.
void Matrix(char v_char, uchar v_uchar, short v_short, ushort v_ushort, int v_int, uint v_uint, long v_long, ulong v_ulong, float v_float, double v_double, bool v_bool, datetime v_datetime, color v_color)
{
   char t_char;
   uchar t_uchar;
   short t_short;
   ushort t_ushort;
   int t_int;
   uint t_uint;
   long t_long;
   ulong t_ulong;
   float t_float;
   double t_double;
   bool t_bool;
   datetime t_datetime;
   color t_color;

   t_char = v_char; // char -> char
   t_uchar = v_char; // char -> uchar
   t_short = v_char; // char -> short
   t_ushort = v_char; // char -> ushort
   t_int = v_char; // char -> int
   t_uint = v_char; // char -> uint
   t_long = v_char; // char -> long
   t_ulong = v_char; // char -> ulong
   t_float = v_char; // char -> float
   t_double = v_char; // char -> double
   t_bool = v_char; // char -> bool
   t_datetime = v_char; // char -> datetime
   t_color = v_char; // char -> color
   t_char = v_uchar; // uchar -> char
   t_uchar = v_uchar; // uchar -> uchar
   t_short = v_uchar; // uchar -> short
   t_ushort = v_uchar; // uchar -> ushort
   t_int = v_uchar; // uchar -> int
   t_uint = v_uchar; // uchar -> uint
   t_long = v_uchar; // uchar -> long
   t_ulong = v_uchar; // uchar -> ulong
   t_float = v_uchar; // uchar -> float
   t_double = v_uchar; // uchar -> double
   t_bool = v_uchar; // uchar -> bool
   t_datetime = v_uchar; // uchar -> datetime
   t_color = v_uchar; // uchar -> color
   t_char = v_short; // short -> char
   t_uchar = v_short; // short -> uchar
   t_short = v_short; // short -> short
   t_ushort = v_short; // short -> ushort
   t_int = v_short; // short -> int
   t_uint = v_short; // short -> uint
   t_long = v_short; // short -> long
   t_ulong = v_short; // short -> ulong
   t_float = v_short; // short -> float
   t_double = v_short; // short -> double
   t_bool = v_short; // short -> bool
   t_datetime = v_short; // short -> datetime
   t_color = v_short; // short -> color
   t_char = v_ushort; // ushort -> char
   t_uchar = v_ushort; // ushort -> uchar
   t_short = v_ushort; // ushort -> short
   t_ushort = v_ushort; // ushort -> ushort
   t_int = v_ushort; // ushort -> int
   t_uint = v_ushort; // ushort -> uint
   t_long = v_ushort; // ushort -> long
   t_ulong = v_ushort; // ushort -> ulong
   t_float = v_ushort; // ushort -> float
   t_double = v_ushort; // ushort -> double
   t_bool = v_ushort; // ushort -> bool
   t_datetime = v_ushort; // ushort -> datetime
   t_color = v_ushort; // ushort -> color
   t_char = v_int; // int -> char
   t_uchar = v_int; // int -> uchar
   t_short = v_int; // int -> short
   t_ushort = v_int; // int -> ushort
   t_int = v_int; // int -> int
   t_uint = v_int; // int -> uint
   t_long = v_int; // int -> long
   t_ulong = v_int; // int -> ulong
   t_float = v_int; // int -> float
   t_double = v_int; // int -> double
   t_bool = v_int; // int -> bool
   t_datetime = v_int; // int -> datetime
   t_color = v_int; // int -> color
   t_char = v_uint; // uint -> char
   t_uchar = v_uint; // uint -> uchar
   t_short = v_uint; // uint -> short
   t_ushort = v_uint; // uint -> ushort
   t_int = v_uint; // uint -> int
   t_uint = v_uint; // uint -> uint
   t_long = v_uint; // uint -> long
   t_ulong = v_uint; // uint -> ulong
   t_float = v_uint; // uint -> float
   t_double = v_uint; // uint -> double
   t_bool = v_uint; // uint -> bool
   t_datetime = v_uint; // uint -> datetime
   t_color = v_uint; // uint -> color
   t_char = v_long; // long -> char
   t_uchar = v_long; // long -> uchar
   t_short = v_long; // long -> short
   t_ushort = v_long; // long -> ushort
   t_int = v_long; // long -> int
   t_uint = v_long; // long -> uint
   t_long = v_long; // long -> long
   t_ulong = v_long; // long -> ulong
   t_float = v_long; // long -> float
   t_double = v_long; // long -> double
   t_bool = v_long; // long -> bool
   t_datetime = v_long; // long -> datetime
   t_color = v_long; // long -> color
   t_char = v_ulong; // ulong -> char
   t_uchar = v_ulong; // ulong -> uchar
   t_short = v_ulong; // ulong -> short
   t_ushort = v_ulong; // ulong -> ushort
   t_int = v_ulong; // ulong -> int
   t_uint = v_ulong; // ulong -> uint
   t_long = v_ulong; // ulong -> long
   t_ulong = v_ulong; // ulong -> ulong
   t_float = v_ulong; // ulong -> float
   t_double = v_ulong; // ulong -> double
   t_bool = v_ulong; // ulong -> bool
   t_datetime = v_ulong; // ulong -> datetime
   t_color = v_ulong; // ulong -> color
   t_char = v_float; // float -> char
   t_uchar = v_float; // float -> uchar
   t_short = v_float; // float -> short
   t_ushort = v_float; // float -> ushort
   t_int = v_float; // float -> int
   t_uint = v_float; // float -> uint
   t_long = v_float; // float -> long
   t_ulong = v_float; // float -> ulong
   t_float = v_float; // float -> float
   t_double = v_float; // float -> double
   t_bool = v_float; // float -> bool
   t_datetime = v_float; // float -> datetime
   t_color = v_float; // float -> color
   t_char = v_double; // double -> char
   t_uchar = v_double; // double -> uchar
   t_short = v_double; // double -> short
   t_ushort = v_double; // double -> ushort
   t_int = v_double; // double -> int
   t_uint = v_double; // double -> uint
   t_long = v_double; // double -> long
   t_ulong = v_double; // double -> ulong
   t_float = v_double; // double -> float
   t_double = v_double; // double -> double
   t_bool = v_double; // double -> bool
   t_datetime = v_double; // double -> datetime
   t_color = v_double; // double -> color
   t_char = v_bool; // bool -> char
   t_uchar = v_bool; // bool -> uchar
   t_short = v_bool; // bool -> short
   t_ushort = v_bool; // bool -> ushort
   t_int = v_bool; // bool -> int
   t_uint = v_bool; // bool -> uint
   t_long = v_bool; // bool -> long
   t_ulong = v_bool; // bool -> ulong
   t_float = v_bool; // bool -> float
   t_double = v_bool; // bool -> double
   t_bool = v_bool; // bool -> bool
   t_datetime = v_bool; // bool -> datetime
   t_color = v_bool; // bool -> color
   t_char = v_datetime; // datetime -> char
   t_uchar = v_datetime; // datetime -> uchar
   t_short = v_datetime; // datetime -> short
   t_ushort = v_datetime; // datetime -> ushort
   t_int = v_datetime; // datetime -> int
   t_uint = v_datetime; // datetime -> uint
   t_long = v_datetime; // datetime -> long
   t_ulong = v_datetime; // datetime -> ulong
   t_float = v_datetime; // datetime -> float
   t_double = v_datetime; // datetime -> double
   t_bool = v_datetime; // datetime -> bool
   t_datetime = v_datetime; // datetime -> datetime
   t_color = v_datetime; // datetime -> color
   t_char = v_color; // color -> char
   t_uchar = v_color; // color -> uchar
   t_short = v_color; // color -> short
   t_ushort = v_color; // color -> ushort
   t_int = v_color; // color -> int
   t_uint = v_color; // color -> uint
   t_long = v_color; // color -> long
   t_ulong = v_color; // color -> ulong
   t_float = v_color; // color -> float
   t_double = v_color; // color -> double
   t_bool = v_color; // color -> bool
   t_datetime = v_color; // color -> datetime
   t_color = v_color; // color -> color
   Print(t_char, t_uchar, t_short, t_ushort, t_int, t_uint, t_long, t_ulong, t_float, t_double, t_bool, t_datetime, t_color);
}
void OnStart()
{
   Matrix(1, 2, 3, 4, 5, 6, 7, 8, 9.5, 10.5, true, D'2026.01.02 03:04:05', clrRed);
}
