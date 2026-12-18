#include "SymTable.h"
using namespace std;

Symbol* SymTable::getSymbol(const string& id) {
    auto it = ids.find(id);
    return it == ids.end() ? nullptr : &it->second;
}

void SymTable::addVar(const string& type, const string& id) {
    ids[id] = Symbol(id, type, "var");
}

void SymTable::addFunc(const string& type, const string& id, const ParamList& params) {
   /*add function symbol*/
}

void SymTable::printVars() {
    cout << "Symbol table: " << name;
    if (parent) cout << " (parent: " << parent->name << ")";
    cout << endl;
    for (auto& p : ids) {
        const Symbol& s = p.second;
        if (s.kind == "var")
            cout << "  var  " << s.type << " " << s.name << " = " << s.value.toString() << endl;
    }
}

SymTable::~SymTable() {
    ids.clear();
}
