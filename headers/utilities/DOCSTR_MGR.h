#pragma once
#include "../windissect_forwards.h"

// Reconstructed from oleaut32.dll by Windissect. 19 member(s).
class DOCSTR_MGR {
public:
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetDecodedDocStrOfHst@DOCSTR_MGR@@QEAAJPEAEPEAPEAG@Z
    long GetDecodedDocStrOfHst(unsigned char *, unsigned short * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetEncodedDocStrOfHst@DOCSTR_MGR@@QEAAJIPEAPEADPEAI@Z
    long GetEncodedDocStrOfHst(unsigned int, char * *, unsigned int *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetHstOfHelpString@DOCSTR_MGR@@QEAAJPEBDPEAI@Z
    long GetHstOfHelpString(char const *, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Init@DOCSTR_MGR@@QEAAJXZ
    long Init();
    // Category: Method | Source: PDB Internal
    // Symbol: ?ProcessDocStrings@DOCSTR_MGR@@QEAAJXZ
    long ProcessDocStrings();
    // Category: Method | Source: PDB Internal
    // Symbol: ?Read@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z
    long Read(STREAM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?Write@DOCSTR_MGR@@QEAAJPEAVSTREAM@@@Z
    long Write(STREAM *);
    // Category: Dtor | Source: PDB Internal
    // Symbol: ??1DOCSTR_MGR@@QEAA@XZ
    ~DOCSTR_MGR();
private:
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddNewWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z
    long AddNewWord(char *, WORD_ENTRY * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?AddWord@DOCSTR_MGR@@AEAAJPEADPEAPEAUWORD_ENTRY@@@Z
    long AddWord(char *, WORD_ENTRY * *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BuildCmptHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@@Z
    long BuildCmptHuffmanTree(HUFFMAN_TREE_MEM *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?BuildHuffmanTree@DOCSTR_MGR@@AEAAJPEAPEAUWORD_ENTRY@@PEAJPEAI@Z
    long BuildHuffmanTree(WORD_ENTRY * *, long *, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?CreateSubTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@0PEAPEAU2@@Z
    long CreateSubTree(HUFFMAN_TREE_MEM *, HUFFMAN_TREE_MEM *, HUFFMAN_TREE_MEM * *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetNthBit@DOCSTR_MGR@@AEAA?AW4_HCODE@@IPEAE@Z
    int GetNthBit(unsigned int, unsigned char *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?GetWord@DOCSTR_MGR@@AEAAJPEAXPEAEPEAIPEADH@Z
    long GetWord(void *, unsigned char *, unsigned int *, char *, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ParseString@DOCSTR_MGR@@AEAAJPEBDPEAPEAPEADPEAI@Z
    long ParseString(char const *, char * * *, unsigned int *);
    // Category: Method | Source: PDB Internal
    // Symbol: ?ReleaseHuffmanTree@DOCSTR_MGR@@AEAAXPEAUHUFFMAN_TREE_MEM@@@Z
    void ReleaseHuffmanTree(HUFFMAN_TREE_MEM *);
    // Category: Accessor | Source: PDB Internal
    // Symbol: ?SetNthBit@DOCSTR_MGR@@AEAAXIPEAEW4_HCODE@@@Z
    void SetNthBit(unsigned int, unsigned char *, int);
    // Category: Method | Source: PDB Internal
    // Symbol: ?TraverseHuffmanTree@DOCSTR_MGR@@AEAAJPEAUHUFFMAN_TREE_MEM@@PEAEI@Z
    long TraverseHuffmanTree(HUFFMAN_TREE_MEM *, unsigned char *, unsigned int);
};
