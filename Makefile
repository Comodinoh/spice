FLEX    ?= flex
BISON   ?= bison
FFLAGS  ?=
BFLAGS  ?=
SRC_DIR ?= src
OUT_DIR ?= bin
NAME    ?= spice

.PHONY: all clean
all:  main.yy.c main.tab.c Analyzer.o SymTable.o
	$(CXX) $(CXXFLAGS) -I$(OUT_DIR) -ggdb -o $(OUT_DIR)/$(NAME) \
	$(OUT_DIR)/main.yy.c $(OUT_DIR)/main.tab.c $(OUT_DIR)/Analyzer.o $(OUT_DIR)/SymTable.o

clean:
	rm -rf $(OUT_DIR)

%.o: $(SRC_DIR)/%.cpp
	@mkdir -p $(OUT_DIR)
	$(CXX) -I$(SRC_DIR) $(CXXFLAGS) -c -o $(OUT_DIR)/$@ $<

%.tab.c: $(SRC_DIR)/%.y
	@mkdir -p $(OUT_DIR)
	$(BISON) $(BFLAGS) -H$(OUT_DIR)/$*.tab.h -o $(OUT_DIR)/$@ $<

%.yy.c: $(SRC_DIR)/%.l
	@mkdir -p $(OUT_DIR)
	$(FLEX) $(FFLAGS) -o $(OUT_DIR)/$@ $<
