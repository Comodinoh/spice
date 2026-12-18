#pragma once
#include <iostream>
#include <map>
#include <string>
#include <string_view>
#include <type_traits>
#include <unordered_map>
#include <utility>
#include <vector>
#include "Value.h"

using namespace std;

// Un parametru al unei functii
class Param {
public:
    string type;
    string name;
    Param(const string& t, const string& n) : type(t), name(n) {}
};

class ParamList {
public:
    vector<Param> params;
    void add(const string& type, const string& name) { params.push_back(Param(type, name)); }
};

enum class Type {
    Named,
    Record,
    Int,
    String
};

class TypeInfo; 

struct TypeInfoNamed {
    string    name;
    TypeInfo* base;
};

struct TypeInfoProc {
    TypeInfo* return_type;
    unordered_map<string, TypeInfo*> params;
};

struct TypeInfoInt {};
struct TypeInfoString {};

struct TypeInfoRecord {
    unordered_map<string, TypeInfo*> fields;
};

struct TypeInfo {
    Type type;
    union {
        TypeInfoNamed*  Named;      
        TypeInfoInt*    Int;
        TypeInfoString* String;
        TypeInfoRecord* Record;
        TypeInfoProc*   Proc;
    } as;
};

class Symbol {
public:
    string name;
    TypeInfo  type_info;     // var: tipul variabilei; func: tipul returnat

    Symbol() {}
    Symbol(string_view n, TypeInfo t)
        : name(n), type_info(t) {}
};

class SymTable {
    string name;
    map<string, TypeInfo> ids;
public:
    SymTable* parent;                             // scope-ul care il contine (nullptr pentru global)

    SymTable(const string& name, SymTable* parent = nullptr) : name(name), parent(parent) {}
    const string& getName() const { return name; }
    bool existsId(const string& id) const { return ids.count(id) > 0; }   // doar in acest scope
    Symbol* getSymbol(const string& id);          // doar in acest scope; nullptr daca nu exista
    void addVar(const TypeInfo type_info, const string& name);
    void addFunc(const TypeInfo type_info, const string& name);
    void printVars();
    ~SymTable();
};
