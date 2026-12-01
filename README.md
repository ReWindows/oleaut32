# oleaut32

What `oleaut32` looks like in every Windows build since Windows 10: its classes,
functions, types and vtables, recovered by [Windissect](https://github.com/razecrs/windissect).

46 distinct binaries so far. Each is one commit, tagged `bin-<key>`.
`windows.json` lists every Windows build and the binary it shipped.

Commits follow build numbers, not release dates. Windows 10 kept getting updates after
Windows 11 began, so a 2025 Windows 10 binary can sit before a 2021 Windows 11 one, and
neighbouring commits can be different Windows versions: compare two specific binaries
rather than reading a big diff between neighbours as one update.

Unofficial: not affiliated with or endorsed by Microsoft. This is analysis output only;
no Microsoft binaries or PDBs are stored here.

## Read it

- `headers/`: recovered C++ class headers.
- `rust/`: generated Rust bindings.
- `structure/`: everything Windissect knows, without addresses, one record per line.
  This is the part to diff.
- `layout/`: the addresses, by record.

## Compare two binaries

```sh
git diff bin-<old key> bin-<new key> -- structure headers
```

The full IR of each binary, with the evidence behind every claim, is attached to the
release of the same name. Without it, rebuild everything but the evidence from the repo:

```sh
windissect rewindows join . --without-build --out ir.json
windissect diff old.json ir.json --markdown-out changes.md
```

Binaries and PDBs come from Microsoft's symbol server, found through
[Winbindex](https://winbindex.m417z.com) by m417z.

## Binaries

| binary | first shipped in | analysis |
| --- | --- | ---: |
| `1436498077-BDDC9705B64C49A9B7ECAB2D02FA66E5-1` | Windows 10.0.10240.0 | 3 |
| `1473221480-7CEC63610F564DE08EE14562E432AFF4-1` | Windows 10.0.10240.17113 | 3 |
| `1488599364-3A5F71141EDB44819FB2F4EDB60C9FB1-1` | Windows 10.0.10240.17319 | 3 |
| `1490681477-77421404B7F249EAB1911CD7E70685BC-1` | Windows 10.0.10240.17354 | 3 |
| `1493337435-1B805238516A452EB02CE50F89E2751B-1` | Windows 10.0.10240.17394 | 3 |
| `1524890792-3FC51CFC64514525BFF7CABBCBB57A65-1` | Windows 10.0.10240.17861 | 3 |
| `1540439285-0EBBAA34AB0F4D33A607F85F6321226B-1` | Windows 10.0.10240.18036 | 3 |
| `1549419608-12488D4A140C4968A0545C95F4C9314D-1` | Windows 10.0.10240.18132 | 3 |
| `1554180030-D1E3D468D33245769E8FB22001027E2D-1` | Windows 10.0.10240.18186 | 3 |
| `1564464930-BB54616AB4474F2EA9459BD277B1DC5C-1` | Windows 10.0.10240.18305 | 3 |
| `1565893837-EAA4899586A74689BC58ADCA50A6EDF6-1` | Windows 10.0.10240.18308 | 3 |
| `1567049146-08F75235CA664C4A88BDE504A92E4108-1` | Windows 10.0.10240.18333 | 3 |
| `1575457143-B856FA1D075C40D9B7BD57AEC356152A-1` | Windows 10.0.10240.18427 | 3 |
| `1588645864-260829F29DB64DA9841D793125C1C58B-1` | Windows 10.0.10240.18575 | 3 |
| `1591080587-568D4507DE984E72860913C1F1FC5FCB-1` | Windows 10.0.10240.18608 | 3 |
| `1594192339-285DE090AA0F4065B0DA18998FF1A4D4-1` | Windows 10.0.10240.18638 | 3 |
| `1610431254-81DF881E85F94E76B0D4B763F8CA0DF3-1` | Windows 10.0.10240.18842 | 3 |
| `1619496609-C6A62D158A1F465F9F22203F06B7827C-1` | Windows 10.0.10240.18932 | 3 |
| `1688500846-2BA76AC410934102993971774DC075F3-1` | Windows 10.0.10240.20048 | 3 |
| `1719469304-42216CD018E146058D9262F0B4C6DFD1-1` | Windows 10.0.10240.20710 | 3 |
| `1446172287-C907A1BE93D944C687331A07686CB7A6-1` | Windows 10.0.10586.0 | 3 |
| `1473222858-945DA6B152634359A550CBCBEBF419AB-1` | Windows 10.0.10586.589 | 3 |
| `1488604628-9F1331793BDF4EDCB039F43D4F642BA4-1` | Windows 10.0.10586.839 | 3 |
| `1490684752-B764B82699D04D12A41A4D8E9193EAA4-1` | Windows 10.0.10586.873 | 3 |
| `1493343734-6BD82E31E8A2451997B162542BEA6895-1` | Windows 10.0.10586.916 | 3 |
| `1468635460-867AA1CDFAAE4F5488F05FB9535075B2-1` | Windows 10.0.14393.0 | 3 |
| `1473223966-11AF184D15484D799DACC2E2552157C5-1` | Windows 10.0.14393.187 | 3 |
| `1476503373-F11839D68D4F47C5BFC16F76734547C9-1` | Windows 10.0.14393.351 | 3 |
| `1478082404-585FA1916AF94063B566A9803B38DB63-1` | Windows 10.0.14393.447 | 3 |
| `1490678818-356688B1641E426FB9492B67E77E07BD-1` | Windows 10.0.14393.1066 | 3 |
| `1493337224-EB8896A9E073488FA394396346B62F7F-1` | Windows 10.0.14393.1198 | 3 |
| `1498028022-0BB221FA583B4F7784423346442AE74A-1` | Windows 10.0.14393.1378 | 3 |
| `1524889918-228F1F08D20345D8B823D1DD6CEEC05C-1` | Windows 10.0.14393.2248 | 3 |
| `1524894129-09336EDB027943FCB46D8C777BE4AD43-1` | Windows 10.0.14393.2273 | 3 |
| `1546668479-4DF775DFDA2146F2B6861A658A4B2BF2-1` | Windows 10.0.14393.2759 | 3 |
| `1549419069-54233CC9705B4A7C818301B389B6D5E2-1` | Windows 10.0.14393.2791 | 3 |
| `1552542472-B12BED32A48B47CF95976B32D9B9C8B4-1` | Windows 10.0.14393.2879 | 3 |
| `1554178364-96157E1378544F66B6C983EBC24D40C1-1` | Windows 10.0.14393.2906 | 3 |
| `1554861325-0148D5C2C5EF4A59BAD1C8CE3B968107-1` | Windows 10.0.14393.2941 | 3 |
| `1564111566-D3A6EC01C5B04FA4800C86A20A9FD6EE-1` | Windows 10.0.14393.3144 | 3 |
| `1565912353-59E43191F4D74214BC845DE54BCDC2CA-1` | Windows 10.0.14393.3181 | 3 |
| `1567213341-9B1829CA60AA4B8B924B746071F62C9A-1` | Windows 10.0.14393.3204 | 3 |
| `1574746819-21D91C84E6144D25A50543007BCD2D19-1` | Windows 10.0.14393.3384 | 3 |
| `1588641742-A8770532C4994265BF095CF08243D30C-1` | Windows 10.0.14393.3686 | 3 |
| `1591074116-D1626FD8B703479F9B54EB8D339C6125-1` | Windows 10.0.14393.3750 | 3 |
| `1594190971-CDEA8D85914D457ABBF558047F01CD36-1` | Windows 10.0.14393.3808 | 3 |
