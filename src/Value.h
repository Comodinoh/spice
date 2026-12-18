#pragma once
#include <string>

using namespace std;

// Wrapper peste valorile de tip int si float.
class Value {
public:
    string type;     
    int    iVal = 0;
    float  fVal = 0;

    Value() {}
    Value(int v)   : type("int"),   iVal(v) {}
    Value(float v) : type("float"), fVal(v) {}

    bool hasValue() const { return !type.empty(); }

    string toString() const {
        if (type == "int")   return to_string(iVal);
        if (type == "float") return to_string(fVal);
        return "-";
    }
};
