# Native Wayland command conformance

> **Generated file.** Regenerate with `node scripts/command-conformance-native.cjs --update-status`.
> Real native Wayland host: Tauri/WebKitGTK shell + native `native-below` CAD session. The
> scenario is evaluated by the app's own `YACR_PROBE_CAD_SCRIPT_FILE` evidence driver and
> calls the production `cad_command`/`cad_status`/pointer-event paths. The pointer and key
> events are **synthetic DOM/IPC events, not a real mouse**. No system screenshot tool is used.
>
> Only Linux Wayland is covered. Windows, macOS and Android are **NOT RUN**.

- Generated: `2026-12-11T10:56:31.220Z`
- Carrier: native-below (Linux Wayland, real Tauri/WebKitGTK + native CAD session)
- Input: synthetic IPC/DOM pointer events through YACR_PROBE_CAD_SCRIPT_FILE (not a real mouse)
- Binary: `target/release/yacr`
- Fixture: `fixtures/dwg/synthetic-four-lines.dwg`

## Summary

| Command | Official reference | Pass | Fail | Blocked | Verdict |
| --- | --- | ---: | ---: | ---: | --- |
| ARC | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-30ECFD30-A1D6-4D60-9DD1-B487603F6772.htm> | 4 | 0 | 0 | PASS |
| ARRAY | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E23F6125-E5E9-4645-9615-23717902C33B.htm> | 1 | 0 | 0 | PASS |
| ARRAYPATH | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D36C46CD-4E17-4A16-A387-C0B158EA5A9E.htm> | 2 | 0 | 0 | PASS |
| BOUNDARY | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-5072D0D0-5DB7-4649-8B2F-1FD5A3FA3643.htm> | 2 | 0 | 0 | PASS |
| CENTERLINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D717F995-1A6E-40AA-851A-FF891DE21DED.htm> | 1 | 0 | 0 | PASS |
| CENTERMARK | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B9BBA2FD-FEB8-4793-8039-D65CD30D8264.htm> | 1 | 0 | 0 | PASS |
| CHSPACE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-CC626232-DC3A-45E1-B3C8-DF3F79186DE2.htm> | 1 | 0 | 0 | PASS |
| CIRCLE | <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-C60B6D5D-AAEB-420F-917F-6E6B47E92F48> | 9 | 0 | 0 | PASS |
| COPY | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1CF9287F-06E8-4D03-8377-2E130862FE02.htm> | 3 | 0 | 0 | PASS |
| -DIMSTYLE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-94111111-1111-2222-3333-444444444444.htm> | 2 | 0 | 0 | PASS |
| -GROUP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2AED1AD1-95C7-4445-9975-4632D809B53C.htm> | 1 | 0 | 0 | PASS |
| -LAYER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7C111111-1111-2222-3333-444444444444.htm> | 6 | 0 | 0 | PASS |
| DATUMAXIS | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-81111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DATUMPLANE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-80111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DETAILVIEW | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-88111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DIMALIGNED | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D7C05A85-8985-4576-B22C-5A795DD5B179.htm> | 6 | 0 | 0 | PASS |
| DIMANGULAR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-6AB63ECB-BBCB-4D0F-B7BE-1674349A1FF9.htm> | 3 | 0 | 0 | PASS |
| DIMBASELINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-19EA3161-D4A0-4280-9707-0A003C5B8A90.htm> | 2 | 0 | 0 | PASS |
| DIMCENTER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A1362329-04E0-4715-B8DA-D1486C80D81F.htm> | 3 | 0 | 0 | PASS |
| DIMCONSTRAINT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-78111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DIMCONTINUE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-45C1A271-9650-4927-858F-B3BDB19B3E6C.htm> | 2 | 0 | 0 | PASS |
| DIMDIAMETER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2E64616D-5C96-46A6-BDA2-9782F9036BE3.htm> | 3 | 0 | 0 | PASS |
| DIMEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-4C422870-32A1-457B-8D1E-BD4AF7967FF1.htm> | 1 | 0 | 0 | PASS |
| DIMLINEAR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E908848F-4621-43D2-B377-FD3FBC2B8848.htm> | 4 | 0 | 0 | PASS |
| DIMORDINATE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7F5C4A2C-117A-486B-A26E-6F8AC2BD9D8A.htm> | 5 | 0 | 0 | PASS |
| DIMOVERRIDE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-45C1A271-9650-4927-858F-B3BDB19B3E6C.htm> | 1 | 0 | 0 | PASS |
| DIMRADIUS | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-99EED401-D7DF-4CF3-95ED-BBD107A13855.htm> | 3 | 0 | 0 | PASS |
| DIMROTATED | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-79E3EEEE-4F8E-4370-848A-AFD4E0DF17B8.htm> | 2 | 0 | 0 | PASS |
| DIMSTYLE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-94111111-1111-2222-3333-444444444444.htm> | 4 | 0 | 0 | PASS |
| DIMTEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B70E17BC-E284-4FD3-9F3D-A9F18C022BDE.htm> | 1 | 0 | 0 | PASS |
| DIVIDE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-3427CA9F-831C-4B53-A903-49EB6378335C.htm> | 2 | 0 | 0 | PASS |
| DRAWDIM | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-85111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DRAWMODELITEMS | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-87111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DRAWNOTE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-83111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DRAWTITLE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-84111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| DRAWVIEW | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-86111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| ELLIPSE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-45F9C588-2BA9-414D-8AFD-FB6B448BF273.htm> | 6 | 0 | 0 | PASS |
| ERASE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-040C580C-63A2-4C98-9964-4573EF8C9514.htm> | 2 | 0 | 0 | PASS |
| FLATTEN | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-84039380-7A83-4969-9465-73C6C8784C1E.htm> | 2 | 0 | 0 | PASS |
| GEOMCONSTRAINT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-77111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| GRADIENT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1AE69094-DFEF-4361-9B1D-E3F5448CCB02.htm> | 1 | 0 | 0 | PASS |
| GROUP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2AED1AD1-95C7-4445-9975-4632D809B53C.htm> | 2 | 0 | 0 | PASS |
| GROUPEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2AED1AD1-95C7-4445-9975-4632D809B53C.htm> | 2 | 0 | 0 | PASS |
| HATCHEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2424838A-4B9D-4577-84E7-AE7949DA31AF.htm> | 3 | 0 | 0 | PASS |
| LAYCUR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-EA22341E-62F1-4C7D-9B14-F83526433C64.htm> | 2 | 0 | 0 | PASS |
| LAYDEL | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A24D1310-E176-4A1E-943C-47211C07F94A.htm> | 2 | 0 | 0 | PASS |
| LAYERP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F266407A-0894-4930-9544-8D4087FD66B9.htm> | 1 | 0 | 0 | PASS |
| LAYERSTATE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F1453A4F-C184-40D9-9EE1-E1149812501A.htm> | 1 | 0 | 0 | PASS |
| LAYFRZ | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E7DB1E23-EB54-4DB7-B168-7725DFE6F100.htm> | 2 | 0 | 0 | PASS |
| LAYISO | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E24B9866-9538-43BF-A3DF-AA7E2341C624.htm> | 1 | 0 | 0 | PASS |
| LAYLCK | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-20F2558A-E1DE-414F-BED2-692066E8E9DA.htm> | 2 | 0 | 0 | PASS |
| LAYMCH | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-73F158B0-8401-4CAE-9204-94C36DF6D409.htm> | 2 | 0 | 0 | PASS |
| LAYMCUR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E44FA50E-DB98-48C4-AE6B-052ED7287497.htm> | 1 | 0 | 0 | PASS |
| LAYMRG | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7D66940F-EC67-4DEC-89BC-82B887EABD6E.htm> | 2 | 0 | 0 | PASS |
| LAYOFF | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BAE680D0-9AD5-4952-A139-B81732D7B5FB.htm> | 2 | 0 | 0 | PASS |
| LAYON | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7E111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| LAYOUT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BCE3AD90-9DE0-488C-9CA4-5FDB9401DCE0.htm> | 5 | 0 | 0 | PASS |
| LAYOUTMERGE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-91111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| LAYOUTWIZARD | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-93111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| LAYTHW | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8590F14F-49DE-40B1-AC90-44EB49ECC9AE.htm> | 1 | 0 | 0 | PASS |
| LAYULK | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-6B23C58C-F9D1-4926-A691-0447EC506E1F.htm> | 2 | 0 | 0 | PASS |
| LAYWALK | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7D111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| LEADER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BC466DEE-ACD8-419A-B017-AB3065336AD7.htm> | 1 | 0 | 0 | PASS |
| LENGTHEN | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-76C74C62-DBAA-41E7-8422-F0EE7E769638.htm> | 3 | 0 | 0 | PASS |
| LEVEL | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-75111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| LEVELEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-76111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| LINE | <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-E8C1190C-A26C-484C-ADDD-DDF81666F69F> | 6 | 0 | 0 | PASS |
| MAKEDRAWING | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-82111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| MATCHPROP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BD476C7C-2CA4-4FB2-8A9E-EAAD5A072445.htm> | 2 | 0 | 0 | PASS |
| MINSERT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A780A2FA-4A2E-4574-950F-E788AB71F527.htm> | 1 | 0 | 0 | PASS |
| MIRROR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-595277C8-9B87-4CFB-A3AF-769537A22F3D.htm> | 3 | 0 | 0 | PASS |
| MLEADERCOLLECT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-CF5FE822-9F89-475D-8724-E0843EE4C5D4.htm> | 2 | 0 | 0 | PASS |
| MLEADEREDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-9B157447-A952-42A2-AF68-98CC7B6F12FD.htm> | 1 | 0 | 0 | PASS |
| MLINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A6839A41-0D81-44F2-953A-220307F9380A.htm> | 1 | 0 | 0 | PASS |
| MOVE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-47CE7325-84C0-4414-80A3-29DC98392709.htm> | 3 | 0 | 0 | PASS |
| MSPACE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-90111111-1111-2222-3333-444444444444.htm> | 2 | 0 | 0 | PASS |
| MTEXT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E6BCE05D-B9E3-4875-BBBC-29134EA6FD51.htm> | 4 | 0 | 0 | PASS |
| MVSETUP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-99111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| NEWSHEET | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7F222222-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| NEWVIEW | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F465283F-5208-4E6C-970E-C7460C3ECBB6.htm> | 2 | 0 | 0 | PASS |
| OFFSET | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C0E4246D-C420-42BD-A6FC-8B1852EFD005.htm> | 3 | 0 | 0 | PASS |
| PEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-0C422AA9-23DD-4650-AD66-68E9D7989E3F.htm> | 2 | 0 | 0 | PASS |
| PLINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-11883C70-6435-4F80-8FB4-F6E933B8FD94.htm> | 5 | 0 | 0 | PASS |
| POINT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-3F5861A1-9A63-42A6-8F12-3395771BAA6D.htm> | 4 | 0 | 0 | PASS |
| POLYGON | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E5CD464D-C0DC-4464-BFDF-50C4ABEC8B91.htm> | 5 | 0 | 0 | PASS |
| PSPACE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8F111111-1111-2222-3333-444444444444.htm> | 2 | 0 | 0 | PASS |
| PURGE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8E111111-1111-2222-3333-444444444444.htm> | 2 | 0 | 0 | PASS |
| QLEADER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-5FEC133A-5EBD-4EFA-9E44-771E85480DAD.htm> | 1 | 0 | 0 | PASS |
| RAY | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A7A32623-24A4-453C-B3DD-877A6E4D6216.htm> | 5 | 0 | 0 | PASS |
| RECTANG | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-188B2DDA-6CD8-4D37-BF26-E6CF27C34C75.htm> | 4 | 0 | 0 | PASS |
| RENAME | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8D111111-1111-2222-3333-444444444444.htm> | 2 | 0 | 0 | PASS |
| ROTATE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1C265537-FBAC-48D5-B448-B72E777071E5.htm> | 3 | 0 | 0 | PASS |
| SCALE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D4E17E51-5000-4AB6-8D6A-6D2AB4863C75.htm> | 3 | 0 | 0 | PASS |
| SCALETEXT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A6C97247-F81C-4D83-BF2B-BE9F6BD55EB0.htm> | 2 | 0 | 0 | PASS |
| SELECTSIMILAR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C160A9C9-1287-4111-8D27-05AFBAA7C29F.htm> | 2 | 0 | 0 | PASS |
| SETBYLAYER | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A9D9FF14-4EF6-4A25-B0F4-506C6B792E9E.htm> | 1 | 0 | 0 | PASS |
| SETVAR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8C111111-1111-2222-3333-444444444444.htm> | 4 | 0 | 0 | PASS |
| SNAP | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F47F4AAF-4859-45D4-846C-3742268834A9.htm> | 1 | 0 | 0 | PASS |
| SPLINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-5E7D51E2-1595-4E0C-85F8-2D7CBD166A08.htm> | 5 | 0 | 0 | PASS |
| SSX | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-386ADF5E-C709-4940-8DB4-909C2760A23F.htm> | 2 | 0 | 0 | PASS |
| TABLE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-367470A6-6E6E-4181-9E53-9B0EC88F50DC.htm> | 1 | 0 | 0 | PASS |
| TABLESTYLE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-95111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| TCASE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-085CF0C0-639C-4A4C-A2FC-CD885A7FDA38.htm> | 2 | 0 | 0 | PASS |
| TCIRCLE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-DEB79D5D-671A-437E-9C0F-3DE44F9C92A5.htm> | 2 | 0 | 0 | PASS |
| TCOUNT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-4B92219C-DA94-4D71-B308-D3818D3C6B8F.htm> | 2 | 0 | 0 | PASS |
| TEXT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D1C664DD-63D9-467E-8EC1-2F5A1777A924.htm> | 4 | 0 | 0 | PASS |
| TEXTEDIT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B184DB8A-7566-4756-A78E-3721960D86DE.htm> | 3 | 0 | 0 | PASS |
| TEXTMASK | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C16E8C64-1DB8-4706-A44D-3C5E0655540D.htm> | 1 | 0 | 0 | PASS |
| TEXTUNMASK | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C59A6D3D-C666-42A2-98A4-F856BB2D4A1F.htm> | 1 | 0 | 0 | PASS |
| TOLERANCE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F83AC6CE-B180-458F-BB88-6EEF424F99C4.htm> | 1 | 0 | 0 | PASS |
| TSCALE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D0836C0C-FC99-4521-8220-06D42D9F46FE.htm> | 2 | 0 | 0 | PASS |
| TXT2MTXT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1E68C8B2-520F-4084-BD20-51DC4A32A7E5.htm> | 1 | 0 | 0 | PASS |
| UNITS | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7A111111-1111-2222-3333-444444444444.htm> | 2 | 0 | 0 | PASS |
| VIEW | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-157824E8-6791-410F-A412-E183D69F3D71.htm> | 3 | 0 | 0 | PASS |
| VPORTS | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-97111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| VSCURRENT | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-92111111-1111-2222-3333-444444444444.htm> | 1 | 0 | 0 | PASS |
| XLINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-40650DCE-E8CA-483C-8E25-7FA9AB6992C1.htm> | 5 | 0 | 0 | PASS |

## ARC

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-30ECFD30-A1D6-4D60-9DD1-B487603F6772.htm>

Exit: stopped after read-back · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `arc.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.arc"}] |
| PASS | `arc.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"圆弧\n0 个点\n指定圆弧的起点\n—, —","found":["指定圆弧的起点","起点"]}}] |
| PASS | `arc.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `arc.native.4` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":4,"after":5}}] |

## ARRAY

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E23F6125-E5E9-4645-9615-23717902C33B.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `array.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":6}}] |

## ARRAYPATH

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D36C46CD-4E17-4A16-A387-C0B158EA5A9E.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `arraypath.native.1` | [{"id":"selectionCount","ok":true,"observed":2}] |
| PASS | `arraypath.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":5}}] |

## BOUNDARY

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-5072D0D0-5DB7-4649-8B2F-1FD5A3FA3643.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `boundary.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.boundary"}] |
| PASS | `boundary.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":2}}] |

## CENTERLINE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D717F995-1A6E-40AA-851A-FF891DE21DED.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `centerline.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":3}}] |

## CENTERMARK

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B9BBA2FD-FEB8-4793-8039-D65CD30D8264.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `centermark.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":3}}] |

## CHSPACE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-CC626232-DC3A-45E1-B3C8-DF3F79186DE2.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `chspace.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowEquals","ok":true,"observed":{"key":"space","value":"paper(1)","group":"entity","mixed":false,"editable":false,"kind":"enum","options":[]}}] |

## CIRCLE

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-C60B6D5D-AAEB-420F-917F-6E6B47E92F48>

Exit: stopped after read-back · 9/9 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `circle.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.circle"}] |
| PASS | `circle.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"圆\n0 个点\n指定圆心或 [三点(3P)/两点(2P)/切点、切点、半径(Ttr)]\n—, —","found":["指定圆心","圆心"]}}] |
| PASS | `circle.native.3` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"圆\n0 个点\n指定圆心或 [三点(3P)/两点(2P)/切点、切点、半径(Ttr)]\n—, —","found":["3P"]}}] |
| PASS | `circle.native.4` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"圆\n0 个点\n指定圆心或 [三点(3P)/两点(2P)/切点、切点、半径(Ttr)]\n—, —","found":["2P"]}}] |
| PASS | `circle.native.5` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"圆\n0 个点\n指定圆心或 [三点(3P)/两点(2P)/切点、切点、半径(Ttr)]\n—, —","found":["Ttr"]}}] |
| PASS | `circle.native.6` | [{"id":"toolKey","ok":true,"observed":"draw.circle3p"}] |
| PASS | `circle.native.7` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":4,"after":5}}] |
| PASS | `circle.native.8` | [{"id":"entityDeltaMin","ok":true,"observed":{"before":5,"after":6}}] |
| PASS | `circle.native.preview` | [{"id":"previewPixels","ok":true,"observed":{"width":1853,"height":1011,"colored":2075,"red":1720,"magenta":0,"preview":1720,"redShare":1,"mean":{"r":216,"g":140,"b":146},"samples":[[51,63,78],[51,63,78],[42,51,62],[49,58,67],[51,63,78],[51,63,78],[39,47,58],[46,55,65],[48,57,66],[33,41,52],[60,72,86],[60,72,86]]}}] |

## COPY

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1CF9287F-06E8-4D03-8377-2E130862FE02.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `copy.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `copy.native.2` | [{"id":"toolKey","ok":true,"observed":"draw.copy"}] |
| PASS | `copy.native.3` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":2}}] |

## -DIMSTYLE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-94111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dash_dimstyle.native.1` | [{"id":"statusEquals:dimStyle","ok":true,"observed":"D2"}] |
| PASS | `dash_dimstyle.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusEquals:dimStyle","ok":true,"observed":"D1"}] |

## -GROUP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2AED1AD1-95C7-4445-9975-4632D809B53C.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dash_group.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":2}},{"id":"groupCount","ok":true,"observed":[{"name":"G1","memberCount":2,"members":[{"entityId":"1","instancePath":[]},{"entityId":"2","instancePath":[]}]}]},{"id":"statusLength:groups","ok":true,"observed":1}] |

## -LAYER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7C111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 6/6 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dash_layer.native.1` | [{"id":"layerCount","ok":true,"observed":2},{"id":"layerEquals:A","ok":true,"observed":{"name":"A","visible":true,"databaseVisible":true,"overridden":false,"current":false,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":true}}] |
| PASS | `dash_layer.native.2` | [{"id":"layerEquals:0","ok":true,"observed":{"name":"0","visible":true,"databaseVisible":true,"overridden":false,"current":false,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":true}},{"id":"layerEquals:A","ok":true,"observed":{"name":"A","visible":true,"databaseVisible":true,"overridden":false,"current":true,"co |
| PASS | `dash_layer.native.3` | [{"id":"layerEquals:A","ok":true,"observed":{"name":"A","visible":true,"databaseVisible":true,"overridden":false,"current":true,"color":{"aci":3,"rgb":"#00ff00"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":true}}] |
| PASS | `dash_layer.native.4` | [{"id":"layerEquals:A","ok":true,"observed":{"name":"A","visible":true,"databaseVisible":true,"overridden":false,"current":true,"color":{"aci":3,"rgb":"#00ff00"},"linetype":"Continuous","lineweight":"35","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":true}}] |
| PASS | `dash_layer.native.5` | [{"id":"layerEquals:A","ok":true,"observed":{"name":"A","visible":true,"databaseVisible":true,"overridden":false,"current":true,"color":{"aci":3,"rgb":"#00ff00"},"linetype":"Continuous","lineweight":"35","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":false}}] |
| PASS | `dash_layer.native.6` | [{"id":"layerCount","ok":true,"observed":2},{"id":"layerAbsent:A","ok":true,"observed":"A"},{"id":"layerEquals:B","ok":true,"observed":{"name":"B","visible":true,"databaseVisible":true,"overridden":false,"current":true,"color":{"aci":3,"rgb":"#00ff00"},"linetype":"Continuous","lineweight":"35","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":false}}] |

## DATUMAXIS

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-81111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `datumaxis.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":1}},{"id":"layerEquals:DATUM_AX1","ok":true,"observed":{"name":"DATUM_AX1","visible":true,"databaseVisible":true,"overridden":false,"current":false,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":true}}] |

## DATUMPLANE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-80111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `datumplane.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":4}},{"id":"layerEquals:DATUM_P1","ok":true,"observed":{"name":"DATUM_P1","visible":true,"databaseVisible":true,"overridden":false,"current":false,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":true}}] |

## DETAILVIEW

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-88111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `detailview.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":18,"after":21}},{"id":"statusEquals:layouts.0.viewportCount","ok":true,"observed":2}] |

## DIMALIGNED

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D7C05A85-8985-4576-B22C-5A795DD5B179.htm>

Exit: stopped after read-back · 6/6 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimaligned.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.dimaligned"}] |
| PASS | `dimaligned.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"对齐标注\n0 个点\n指定第一条尺寸界线原点\n—, —","found":["尺寸界线原点"]}}] |
| PASS | `dimaligned.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `dimaligned.native.4` | [{"id":"points","ok":true,"observed":2}] |
| PASS | `dimaligned.native.5` | [{"id":"points","ok":true,"observed":3}] |
| PASS | `dimaligned.native.6` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":1}}] |

## DIMANGULAR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-6AB63ECB-BBCB-4D0F-B7BE-1674349A1FF9.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimangular.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.dimangular"}] |
| PASS | `dimangular.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"角度标注\n0 个点\n选择一条直线，或指定角的顶点\n—, —","found":["选择一条直线","顶点"]}}] |
| PASS | `dimangular.native.3` | [{"id":"toolKey","ok":true,"observed":"draw.dimangular"}] |

## DIMBASELINE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-19EA3161-D4A0-4280-9707-0A003C5B8A90.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimbaseline.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.dimbaseline"}] |
| PASS | `dimbaseline.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":3}}] |

## DIMCENTER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A1362329-04E0-4715-B8DA-D1486C80D81F.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimcenter.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.dimcenter"}] |
| PASS | `dimcenter.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"圆心标记\n0 个点\n选择圆弧或圆\n—, —","found":["圆弧或圆"]}}] |
| PASS | `dimcenter.native.3` | [{"id":"toolKey","ok":true,"observed":"draw.dimcenter"}] |

## DIMCONSTRAINT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-78111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimconstraint.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"statusEquals:constraintCount","ok":true,"observed":1}] |

## DIMCONTINUE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-45C1A271-9650-4927-858F-B3BDB19B3E6C.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimcontinue.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.dimcontinue"}] |
| PASS | `dimcontinue.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":3}}] |

## DIMDIAMETER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2E64616D-5C96-46A6-BDA2-9782F9036BE3.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimdiameter.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.dimdiameter"}] |
| PASS | `dimdiameter.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"直径标注\n0 个点\n选择圆弧或圆\n—, —","found":["圆弧或圆"]}}] |
| PASS | `dimdiameter.native.3` | [{"id":"toolKey","ok":true,"observed":"draw.dimdiameter"}] |

## DIMEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-4C422870-32A1-457B-8D1E-BD4AF7967FF1.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimedit.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}}] |

## DIMLINEAR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E908848F-4621-43D2-B377-FD3FBC2B8848.htm>

Exit: stopped after read-back · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimlinear.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.dimlinear"}] |
| PASS | `dimlinear.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"线性标注\n0 个点\n指定第一条尺寸界线原点\n—, —","found":["第一条尺寸界线","指定第一条"]}}] |
| PASS | `dimlinear.native.3` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"线性标注\n2 个点\n指定尺寸线位置（水平或垂直）\n1.801, 0.648","found":["尺寸线位置","指定尺寸线位置"]}}] |
| PASS | `dimlinear.native.4` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":4,"after":5}}] |

## DIMORDINATE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7F5C4A2C-117A-486B-A26E-6F8AC2BD9D8A.htm>

Exit: stopped after read-back · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimordinate.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.dimordinate"}] |
| PASS | `dimordinate.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"坐标标注\n0 个点\n指定特征点\n—, —","found":["特征点"]}}] |
| PASS | `dimordinate.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `dimordinate.native.4` | [{"id":"points","ok":true,"observed":2}] |
| PASS | `dimordinate.native.5` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":1}}] |

## DIMOVERRIDE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-45C1A271-9650-4927-858F-B3BDB19B3E6C.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimoverride.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}}] |

## DIMRADIUS

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-99EED401-D7DF-4CF3-95ED-BBD107A13855.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimradius.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.dimradius"}] |
| PASS | `dimradius.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"半径标注\n0 个点\n选择圆弧或圆\n—, —","found":["圆弧或圆"]}}] |
| PASS | `dimradius.native.3` | [{"id":"toolKey","ok":true,"observed":"draw.dimradius"}] |

## DIMROTATED

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-79E3EEEE-4F8E-4370-848A-AFD4E0DF17B8.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimrotated.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.dimrotated"}] |
| PASS | `dimrotated.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":1}}] |

## DIMSTYLE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-94111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimstyle.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusEquals:dimStyle","ok":true,"observed":"D1"}] |
| PASS | `dimstyle.native.2` | [{"id":"statusEquals:dimStyle","ok":true,"observed":"D2"}] |
| PASS | `dimstyle.native.3` | [{"id":"statusEquals:dimStyle","ok":true,"observed":"D1"}] |
| PASS | `dimstyle.native.4` | [{"id":"statusEquals:dimStyle","ok":true,"observed":"D3"}] |

## DIMTEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B70E17BC-E284-4FD3-9F3D-A9F18C022BDE.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimtedit.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}}] |

## DIVIDE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-3427CA9F-831C-4B53-A903-49EB6378335C.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `divide.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `divide.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":3}}] |

## DRAWDIM

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-85111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `drawdim.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":18,"after":22}}] |

## DRAWMODELITEMS

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-87111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `drawmodelitems.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":18,"after":22}}] |

## DRAWNOTE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-83111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `drawnote.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":18,"after":19}}] |

## DRAWTITLE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-84111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `drawtitle.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":18,"after":18}},{"id":"statusEquals:layouts.0.titleFields.0.value","ok":true,"observed":"NEWTITLE"}] |

## DRAWVIEW

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-86111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `drawview.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":18,"after":20}},{"id":"statusEquals:layouts.0.viewportCount","ok":true,"observed":2}] |

## ELLIPSE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-45F9C588-2BA9-414D-8AFD-FB6B448BF273.htm>

Exit: stopped after read-back · 6/6 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `ellipse.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.ellipse"}] |
| PASS | `ellipse.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"椭圆\n0 个点\n指定轴端点（第一条轴）\n—, —","found":["轴端点"]}}] |
| PASS | `ellipse.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `ellipse.native.4` | [{"id":"points","ok":true,"observed":2}] |
| PASS | `ellipse.native.5` | [{"id":"points","ok":true,"observed":3}] |
| PASS | `ellipse.native.6` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":1}}] |

## ERASE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-040C580C-63A2-4C98-9964-4573EF8C9514.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `erase.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `erase.native.2` | [{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":0}},{"id":"selectionCount","ok":true,"observed":0}] |

## FLATTEN

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-84039380-7A83-4969-9465-73C6C8784C1E.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `flatten.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `flatten.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowChangedFrom","ok":true,"observed":{"before":"0.000000, 0.000000, 5.000000","after":"0.000000, 0.000000, 0.000000"}}] |

## GEOMCONSTRAINT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-77111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `geomconstraint.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"statusEquals:constraintCount","ok":true,"observed":1}] |

## GRADIENT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1AE69094-DFEF-4361-9B1D-E3F5448CCB02.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `gradient.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":2}}] |

## GROUP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2AED1AD1-95C7-4445-9975-4632D809B53C.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `group.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":2}},{"id":"groupCount","ok":true,"observed":[{"name":"G1","memberCount":2,"members":[{"entityId":"1","instancePath":[]},{"entityId":"2","instancePath":[]}]}]}] |
| PASS | `group.native.2` | [{"id":"groupCount","ok":true,"observed":[]},{"id":"statusLength:groups","ok":true,"observed":0}] |

## GROUPEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2AED1AD1-95C7-4445-9975-4632D809B53C.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `groupedit.native.1` | [{"id":"statusEquals:groups.0.memberCount","ok":true,"observed":2}] |
| PASS | `groupedit.native.2` | [{"id":"statusEquals:groups.0.memberCount","ok":true,"observed":1}] |

## HATCHEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-2424838A-4B9D-4577-84E7-AE7949DA31AF.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `hatchedit.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `hatchedit.native.2` | [{"id":"toolKey","ok":true,"observed":"draw.hatch"}] |
| PASS | `hatchedit.native.3` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":2}}] |

## LAYCUR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-EA22341E-62F1-4C7D-9B14-F83526433C64.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `laycur.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `laycur.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowChangedFrom","ok":true,"observed":{"before":"A (1)","after":"0 (0)"}}] |

## LAYDEL

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A24D1310-E176-4A1E-943C-47211C07F94A.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `laydel.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `laydel.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":0}},{"id":"layerCount","ok":true,"observed":1},{"id":"layerAbsent:A","ok":true,"observed":"A"}] |

## LAYERP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F266407A-0894-4930-9544-8D4087FD66B9.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `layerp.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"layerEquals:A","ok":true,"observed":{"name":"A","visible":true,"databaseVisible":true,"overridden":false,"current":false,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":true}}] |

## LAYERSTATE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F1453A4F-C184-40D9-9EE1-E1149812501A.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `layerstate.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"layerEquals:A","ok":true,"observed":{"name":"A","visible":false,"databaseVisible":false,"overridden":false,"current":false,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":false,"off":true,"plottable":true}}] |

## LAYFRZ

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E7DB1E23-EB54-4DB7-B168-7725DFE6F100.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `layfrz.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `layfrz.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"layerEquals:A","ok":true,"observed":{"name":"A","visible":false,"databaseVisible":false,"overridden":false,"current":false,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":true,"off":false,"plottable":true}}] |

## LAYISO

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E24B9866-9538-43BF-A3DF-AA7E2341C624.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `layiso.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":2}},{"id":"layerEquals:0","ok":true,"observed":{"name":"0","visible":true,"databaseVisible":true,"overridden":false,"current":true,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":true}},{"id":"layerEqual |

## LAYLCK

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-20F2558A-E1DE-414F-BED2-692066E8E9DA.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `laylck.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `laylck.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"layerEquals:A","ok":true,"observed":{"name":"A","visible":true,"databaseVisible":true,"overridden":false,"current":false,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":true,"frozen":false,"off":false,"plottable":true}}] |

## LAYMCH

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-73F158B0-8401-4CAE-9204-94C36DF6D409.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `laymch.native.1` | [{"id":"selectionCount","ok":true,"observed":2}] |
| PASS | `laymch.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":2}},{"id":"selectionRowEquals","ok":true,"observed":{"key":"layer","value":"A (1)","group":"entity","mixed":false,"editable":true,"kind":"enum","options":["0","A","B"]}}] |

## LAYMCUR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E44FA50E-DB98-48C4-AE6B-052ED7287497.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `laymcur.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"layerEquals:0","ok":true,"observed":{"name":"0","visible":true,"databaseVisible":true,"overridden":false,"current":false,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":true}},{"id":"layerEqua |

## LAYMRG

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7D66940F-EC67-4DEC-89BC-82B887EABD6E.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `laymrg.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `laymrg.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"layerCount","ok":true,"observed":1},{"id":"layerAbsent:A","ok":true,"observed":"A"}] |

## LAYOFF

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BAE680D0-9AD5-4952-A139-B81732D7B5FB.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `layoff.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `layoff.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"layerEquals:0","ok":true,"observed":{"name":"0","visible":true,"databaseVisible":true,"overridden":false,"current":true,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":true}},{"id":"layerEqual |

## LAYON

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7E111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `layon.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"layerEquals:A","ok":true,"observed":{"name":"A","visible":true,"databaseVisible":true,"overridden":false,"current":false,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":true}}] |

## LAYOUT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BCE3AD90-9DE0-488C-9CA4-5FDB9401DCE0.htm>

Exit: stopped after read-back · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `layout.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusLength:layouts","ok":true,"observed":1}] |
| PASS | `layout.native.2` | [{"id":"statusEquals:layouts.0.name","ok":true,"observed":"L2"}] |
| PASS | `layout.native.3` | [{"id":"statusEquals:activeSpace.kind","ok":true,"observed":"paper"},{"id":"statusEquals:activeSpace.id","ok":true,"observed":1},{"id":"statusEquals:layouts.0.name","ok":true,"observed":"L1"}] |
| PASS | `layout.native.4` | [{"id":"statusLength:layouts","ok":true,"observed":2},{"id":"statusEquals:layouts.1.name","ok":true,"observed":"L2"}] |
| PASS | `layout.native.5` | [{"id":"statusLength:layouts","ok":true,"observed":1},{"id":"statusEquals:layouts.0.name","ok":true,"observed":"L2"}] |

## LAYOUTMERGE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-91111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `layoutmerge.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusLength:layouts","ok":true,"observed":1},{"id":"statusEquals:layouts.0.name","ok":true,"observed":"L2"}] |

## LAYOUTWIZARD

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-93111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `layoutwizard.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusLength:layouts","ok":true,"observed":1},{"id":"statusEquals:layouts.0.name","ok":true,"observed":"W1"}] |

## LAYTHW

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8590F14F-49DE-40B1-AC90-44EB49ECC9AE.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `laythw.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"layerEquals:A","ok":true,"observed":{"name":"A","visible":true,"databaseVisible":true,"overridden":false,"current":false,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":true}}] |

## LAYULK

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-6B23C58C-F9D1-4926-A691-0447EC506E1F.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `layulk.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `layulk.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"layerEquals:A","ok":true,"observed":{"name":"A","visible":true,"databaseVisible":true,"overridden":false,"current":false,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":true}}] |

## LAYWALK

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7D111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `laywalk.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":2}},{"id":"layerEquals:A","ok":true,"observed":{"name":"A","visible":true,"databaseVisible":true,"overridden":false,"current":false,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","transparency":"0","locked":false,"frozen":false,"off":false,"plottable":true}},{"id":"layerEqua |

## LEADER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BC466DEE-ACD8-419A-B017-AB3065336AD7.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `leader.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":1}}] |

## LENGTHEN

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-76C74C62-DBAA-41E7-8422-F0EE7E769638.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `lengthen.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `lengthen.native.2` | [{"id":"toolKey","ok":true,"observed":"draw.lengthen"}] |
| PASS | `lengthen.native.3` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowChangedFrom","ok":true,"observed":{"before":"463.250000","after":"473.250000"}}] |

## LEVEL

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-75111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `level.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":2}},{"id":"statusEquals:levels.0.name","ok":true,"observed":"L1"},{"id":"statusEquals:levels.0.elevation","ok":true,"observed":3.5}] |

## LEVELEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-76111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `leveledit.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":2}},{"id":"statusEquals:levels.0.elevation","ok":true,"observed":4.5}] |

## LINE

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-E8C1190C-A26C-484C-ADDD-DDF81666F69F>

Exit: stopped after read-back · 6/6 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `line.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.line"}] |
| PASS | `line.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"直线\n可继续添加点，按回车结束\n指定第一个点\n—, —","found":["指定第一个点","第一个点"]}}] |
| PASS | `line.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `line.native.4` | [{"id":"points","ok":true,"observed":2}] |
| PASS | `line.native.preview` | [{"id":"previewPixels","ok":true,"observed":{"width":1853,"height":1011,"colored":848,"red":493,"magenta":0,"preview":493,"redShare":1,"mean":{"r":166,"g":121,"b":136},"samples":[[51,63,78],[51,63,78],[42,51,62],[49,58,67],[51,63,78],[51,63,78],[39,47,58],[46,55,65],[48,57,66],[33,41,52],[60,72,86],[60,72,86]]}}] |
| PASS | `line.native.preview.red` | [{"id":"redShare","ok":true,"observed":{"redShare":1,"red":493,"magenta":0,"mean":{"r":166,"g":121,"b":136}}}] |

## MAKEDRAWING

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-82111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `makedrawing.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":18}},{"id":"statusLength:layouts","ok":true,"observed":1}] |

## MATCHPROP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-BD476C7C-2CA4-4FB2-8A9E-EAAD5A072445.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `matchprop.native.1` | [{"id":"selectionCount","ok":true,"observed":2}] |
| PASS | `matchprop.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":2}}] |

## MINSERT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A780A2FA-4A2E-4574-950F-E788AB71F527.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `minsert.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":6}}] |

## MIRROR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-595277C8-9B87-4CFB-A3AF-769537A22F3D.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `mirror.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `mirror.native.2` | [{"id":"toolKey","ok":true,"observed":"draw.mirror"}] |
| PASS | `mirror.native.3` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":2}}] |

## MLEADERCOLLECT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-CF5FE822-9F89-475D-8724-E0843EE4C5D4.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `mleadercollect.native.1` | [{"id":"selectionCount","ok":true,"observed":2}] |
| PASS | `mleadercollect.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":1}}] |

## MLEADEREDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-9B157447-A952-42A2-AF68-98CC7B6F12FD.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `mleaderedit.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}}] |

## MLINE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A6839A41-0D81-44F2-953A-220307F9380A.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `mline.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":2}}] |

## MOVE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-47CE7325-84C0-4414-80A3-29DC98392709.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `move.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `move.native.2` | [{"id":"toolKey","ok":true,"observed":"draw.move"}] |
| PASS | `move.native.3` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowChangedFrom","ok":true,"observed":{"before":"-370.599976, 116.960007, 0.000000","after":"55.999571, 29.555373, 0.000000"}}] |

## MSPACE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-90111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `mspace.native.1` | [{"id":"statusEquals:activeSpace.kind","ok":true,"observed":"paper"}] |
| PASS | `mspace.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusEquals:activeSpace.kind","ok":true,"observed":"model"}] |

## MTEXT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E6BCE05D-B9E3-4875-BBBC-29134EA6FD51.htm>

Exit: stopped after read-back · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `mtext.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.mtext"}] |
| PASS | `mtext.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"多行文字\n0 个点\n指定文字边框的第一个角点（插入点）\n—, —","found":["第一个角点"]}}] |
| PASS | `mtext.native.3` | [{"id":"points","ok":true,"observed":2}] |
| PASS | `mtext.native.4` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":1}}] |

## MVSETUP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-99111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `mvsetup.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusEquals:layouts.0.viewportCount","ok":true,"observed":4}] |

## NEWSHEET

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7F222222-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `newsheet.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":18}},{"id":"statusLength:layouts","ok":true,"observed":1},{"id":"statusEquals:layouts.0.name","ok":true,"observed":"Sheet1"}] |

## NEWVIEW

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F465283F-5208-4E6C-970E-C7460C3ECBB6.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `newview.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusLength:views","ok":true,"observed":1}] |
| PASS | `newview.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusLength:views","ok":true,"observed":1}] |

## OFFSET

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C0E4246D-C420-42BD-A6FC-8B1852EFD005.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `offset.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `offset.native.2` | [{"id":"toolKey","ok":true,"observed":"draw.offset"}] |
| PASS | `offset.native.3` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":2}}] |

## PEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-0C422AA9-23DD-4650-AD66-68E9D7989E3F.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `pedit.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `pedit.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowChangedFrom","ok":true,"observed":{"before":"false","after":"true"}}] |

## PLINE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-11883C70-6435-4F80-8FB4-F6E933B8FD94.htm>

Exit: stopped after read-back · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `pline.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.polyline"}] |
| PASS | `pline.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"多段线\n可继续添加点，按回车结束\n指定起点\n—, —","found":["指定起点","起点"]}}] |
| PASS | `pline.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `pline.native.4` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"多段线\n可继续添加点，按回车结束\n指定下一点（按回车结束）\n0.748, 0.737","found":["指定下一点","下一点"]}}] |
| PASS | `pline.native.5` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":4,"after":5}}] |

## POINT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-3F5861A1-9A63-42A6-8F12-3395771BAA6D.htm>

Exit: stopped after read-back · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `point.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.point"}] |
| PASS | `point.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"点\n0 个点\n指定点\n—, —","found":["指定点"]}}] |
| PASS | `point.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `point.native.4` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":1}}] |

## POLYGON

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E5CD464D-C0DC-4464-BFDF-50C4ABEC8B91.htm>

Exit: stopped after read-back · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `polygon.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.polygon"}] |
| PASS | `polygon.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"正多边形\n0 个点\n—, —","found":["多边形"]}}] |
| PASS | `polygon.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `polygon.native.4` | [{"id":"points","ok":true,"observed":2}] |
| PASS | `polygon.native.5` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":1}}] |

## PSPACE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8F111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `pspace.native.1` | [{"id":"statusEquals:activeSpace.kind","ok":true,"observed":"model"}] |
| PASS | `pspace.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusEquals:activeSpace.kind","ok":true,"observed":"paper"}] |

## PURGE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8E111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `purge.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"layerCount","ok":true,"observed":1},{"id":"layerAbsent:A","ok":true,"observed":"A"}] |
| PASS | `purge.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"statusLength:blocks","ok":true,"observed":0}] |

## QLEADER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-5FEC133A-5EBD-4EFA-9E44-771E85480DAD.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `qleader.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":1}}] |

## RAY

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A7A32623-24A4-453C-B3DD-877A6E4D6216.htm>

Exit: stopped after read-back · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `ray.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.ray"}] |
| PASS | `ray.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"射线\n0 个点\n指定射线起点\n—, —","found":["起点"]}}] |
| PASS | `ray.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `ray.native.4` | [{"id":"points","ok":true,"observed":2}] |
| PASS | `ray.native.5` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":1}}] |

## RECTANG

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-188B2DDA-6CD8-4D37-BF26-E6CF27C34C75.htm>

Exit: stopped after read-back · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `rectang.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.rectang"}] |
| PASS | `rectang.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"矩形\n0 个点\n指定第一个角点或 [倒角(C)/标高(E)/圆角(F)/厚度(T)/宽度(W)]\n—, —","found":["指定第一个角点","第一个角点"]}}] |
| PASS | `rectang.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `rectang.native.4` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":4,"after":5}}] |

## RENAME

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8D111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `rename.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"layerCount","ok":true,"observed":2},{"id":"layerAbsent:A","ok":true,"observed":"A"},{"id":"layerEquals:B","ok":true,"observed":{"name":"B","visible":true,"databaseVisible":true,"overridden":false,"current":false,"color":{"aci":7,"rgb":"#ffffff"},"linetype":"Continuous","lineweight":"ByLayer","tran |
| PASS | `rename.native.2` | [{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":2}},{"id":"statusLength:blocks","ok":true,"observed":1},{"id":"statusEquals:blocks.0.name","ok":true,"observed":"B2"}] |

## ROTATE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1C265537-FBAC-48D5-B448-B72E777071E5.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `rotate.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `rotate.native.2` | [{"id":"toolKey","ok":true,"observed":"draw.rotate"}] |
| PASS | `rotate.native.3` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowChangedFrom","ok":true,"observed":{"before":"-370.599976, 116.960007, 0.000000","after":"-372.721627, 107.920770, 0.000000"}}] |

## SCALE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D4E17E51-5000-4AB6-8D6A-6D2AB4863C75.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `scale.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `scale.native.2` | [{"id":"toolKey","ok":true,"observed":"draw.scale"}] |
| PASS | `scale.native.3` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowChangedFrom","ok":true,"observed":{"before":"468.982063","after":"266.056657"}}] |

## SCALETEXT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A6C97247-F81C-4D83-BF2B-BE9F6BD55EB0.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `scaletext.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `scaletext.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowChangedFrom","ok":true,"observed":{"before":"2.500000","after":"5.000000"}}] |

## SELECTSIMILAR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C160A9C9-1287-4111-8D27-05AFBAA7C29F.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `selectsimilar.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `selectsimilar.native.2` | [{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":2}},{"id":"selectionCount","ok":true,"observed":2}] |

## SETBYLAYER

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-A9D9FF14-4EF6-4A25-B0F4-506C6B792E9E.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `setbylayer.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowChangedFrom","ok":true,"observed":{"before":"aci:1","after":"ByLayer"}}] |

## SETVAR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-8C111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `setvar.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusEquals:snapSpacing","ok":true,"observed":7}] |
| PASS | `setvar.native.2` | [{"id":"statusEquals:snapGridEnabled","ok":true,"observed":true}] |
| PASS | `setvar.native.3` | [{"id":"statusEquals:orthoEnabled","ok":true,"observed":true}] |
| PASS | `setvar.native.4` | [{"id":"statusEquals:gridEnabled","ok":true,"observed":true}] |

## SNAP

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F47F4AAF-4859-45D4-846C-3742268834A9.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `snap.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusEquals:snapGridEnabled","ok":true,"observed":true}] |

## SPLINE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-5E7D51E2-1595-4E0C-85F8-2D7CBD166A08.htm>

Exit: stopped after read-back · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `spline.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.spline"}] |
| PASS | `spline.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"样条曲线\n可继续添加点，按回车结束\n指定第一点\n—, —","found":["第一点"]}}] |
| PASS | `spline.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `spline.native.4` | [{"id":"points","ok":true,"observed":4}] |
| PASS | `spline.native.5` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":1}}] |

## SSX

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-386ADF5E-C709-4940-8DB4-909C2760A23F.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `ssx.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `ssx.native.2` | [{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":2}},{"id":"selectionCount","ok":true,"observed":2}] |

## TABLE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-367470A6-6E6E-4181-9E53-9B0EC88F50DC.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `table.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":1}}] |

## TABLESTYLE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-95111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `tablestyle.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowEquals","ok":true,"observed":{"key":"style_name","value":"T1","group":"text","mixed":false,"editable":false,"kind":"text","options":[]}},{"id":"selectionRowChangedFrom","ok":true,"observed":{"before":"Standard","after":"T1"}}] |

## TCASE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-085CF0C0-639C-4A4C-A2FC-CD885A7FDA38.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `tcase.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `tcase.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowChangedFrom","ok":true,"observed":{"before":"hello","after":"HELLO"}}] |

## TCIRCLE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-DEB79D5D-671A-437E-9C0F-3DE44F9C92A5.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `tcircle.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `tcircle.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":2}}] |

## TCOUNT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-4B92219C-DA94-4D71-B308-D3818D3C6B8F.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `tcount.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `tcount.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowChangedFrom","ok":true,"observed":{"before":"A","after":"1"}}] |

## TEXT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D1C664DD-63D9-467E-8EC1-2F5A1777A924.htm>

Exit: stopped after read-back · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `text.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.text"}] |
| PASS | `text.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"文字\n0 个点\n指定文字插入点\n—, —","found":["插入点"]}}] |
| PASS | `text.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `text.native.4` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":1}}] |

## TEXTEDIT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-B184DB8A-7566-4756-A78E-3721960D86DE.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `textedit.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.textedit"}] |
| PASS | `textedit.native.2` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `textedit.native.3` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowEquals","ok":true,"observed":{"key":"text","value":"New","group":"text","mixed":false,"editable":false,"kind":"text","options":[]}}] |

## TEXTMASK

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C16E8C64-1DB8-4706-A44D-3C5E0655540D.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `textmask.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":2}}] |

## TEXTUNMASK

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-C59A6D3D-C666-42A2-98A4-F856BB2D4A1F.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `textunmask.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":1}}] |

## TOLERANCE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-F83AC6CE-B180-458F-BB88-6EEF424F99C4.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `tolerance.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":4}}] |

## TSCALE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-D0836C0C-FC99-4521-8220-06D42D9F46FE.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `tscale.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `tscale.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowChangedFrom","ok":true,"observed":{"before":"2.500000","after":"5.000000"}}] |

## TXT2MTXT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-1E68C8B2-520F-4084-BD20-51DC4A32A7E5.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `txt2mtxt.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":2,"after":1}}] |

## UNITS

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-7A111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `units.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusEquals:units.lengthFormat","ok":true,"observed":"scientific"}] |
| PASS | `units.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusEquals:units.angleFormat","ok":true,"observed":"radians"},{"id":"statusEquals:units.anglePrecision","ok":true,"observed":2}] |

## VIEW

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-157824E8-6791-410F-A412-E183D69F3D71.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `view.native.1` | [{"id":"statusEquals:camera.scale","ok":true,"observed":0.5}] |
| PASS | `view.native.2` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusEquals:camera.scale","ok":true,"observed":1}] |
| PASS | `view.native.3` | [{"id":"statusLength:views","ok":true,"observed":0}] |

## VPORTS

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-97111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `vports.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusEquals:layouts.0.viewportCount","ok":true,"observed":4}] |

## VSCURRENT

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-92111111-1111-2222-3333-444444444444.htm>

Exit: stopped after read-back · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `vscurrent.native.1` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":0,"after":0}},{"id":"statusEquals:visualStyle","ok":true,"observed":"WIREFRAME"}] |

## XLINE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-40650DCE-E8CA-483C-8E25-7FA9AB6992C1.htm>

Exit: stopped after read-back · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `xline.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.xline"}] |
| PASS | `xline.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"构造线\n0 个点\n指定构造线上的点\n—, —","found":["点"]}}] |
| PASS | `xline.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `xline.native.4` | [{"id":"points","ok":true,"observed":2}] |
| PASS | `xline.native.5` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":0,"after":1}}] |

## Scope

- The app is launched under `GDK_BACKEND=wayland` with the `native-below` carrier; an
  X11/XWayland carrier is never substituted.
- Pointer clicks are `PointerEvent` dispatches on `.native-input`; commands are typed into
  the production `#cad-command` input. These are synthetic inputs, not OS-level events.
- The harness reads the host's own `cad_status` after every assertion; it does not invent
  an outcome. A crash or missing read-back is `BLOCKED`, never a pass.
- The catalog route smoke and the web deep specs are separate: see `catalog-status.md` and
  `status.md`.

