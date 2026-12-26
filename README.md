<h1 align="center">Smozy (سموزي)</h1>
<p align="center">
  واجهة ويندوز 11 زجاجية خفيفة ومستوحاة من <a href="https://github.com/fursonek/smooth">Smooth</a>، مصممة خصيصاً للعالم العربي.<br/>
  A native Windows 11 glass shell inspired by <a href="https://github.com/fursonek/smooth">Smooth</a>, crafted for the Arab world.
</p>

---

## الميزات (العربية)

- **الجزيرة الذكية المتحركة (`Pill`)** ثابتة العرض مع حركة انسيابية ناعمة من أعلى لأسفل، تتبدل تلقائياً بين:
  - **المعالج والرامات والقرص** (مع إطار تقدم ملون دائري حول الكبسولة + الحرارة إن توفرت).
  - **الصلاة القادمة** مع **بار الوقت المتبقي** حتى دخول الوقت.
  - **سرعة الإنترنت** (تنزيل / رفع مباشر).
  - **أسعار الذهب والعملات اليومية** (الذهب عيار `24 / 21 / 18`، الدولار `USD`، اليورو `EUR`، الريال السعودي `SAR`) مقابل أي عملة تختارها (`ج.م / ر.س / د.إ / د.ك / ر.ق / $ / €`) مع حفظ محلي (`cache`).
  - **الطقس** (اختياري).
- **مواقيت الصلاة والتاريخ الهجري**:
  - حساب فلكي محلي بدون إنترنت (`مصر`, `أم القرى`, `MWL`, `كراتشي`, `ISNA`).
  - اختيار جاهز للمدن العربية (القاهرة، الإسكندرية، الرياض، جدة، دبي، الكويت، الدوحة، عمّان).
  - التاريخ الهجري مع إمكانية التعديل (`-2 .. +2`)، يظهر مع الميلادي عند الضغط على التاريخ.
- **الأذكار الدورية**: تتمدد الجزيرة للأعلى لعرض ذكر قصير مع شريط عد تنازلي وفق التكرار والمدة المحددين.
- **شريط الميديا والموسيقى**: يبقى ثابتاً في الجزيرة أثناء التشغيل مع أزرار (**السابق / تشغيل–إيقاف / التالي**) وكارت كامل داخل الرئيسية.
- **البلوتوث والأجهزة المتصلة**: أيقونة بلوتوث تفتح لوحة سريعة لزر التشغيل وزر `+` لإضافة جهاز مع بطاقات الأجهزة.
- **بار الصوت ولغة الكتابة**: تحكم مباشر في الصوت (سحب أو اسكرول فوق بار الصوت فقط)، وعرض لغة الكيبورد (**`ع`** / **`en`**).
- **تخصيص كامل**: ثيمات جاهزة (**زمردي إسلامي / ليلي هادئ / زجاجي شفاف / نهاري فاتح**)، تحكم في مدة عرض كل شريحة، السحب الحر للجُزر، وأزرار **الأدوات** لتفعيل/إلغاء كل ميزة، ودعم كامل للغة العربية.

## التشغيل والبناء

```powershell
# البناء السريع
cargo build --profile fast

# التشغيل التجريبي بجانب شريط مهام ويندوز (بدون استبداله)
.\target\fast\smozy.exe --try

# التشغيل الكامل
.\target\fast\smozy.exe

# إغلاق البرنامج واستعادة شريط المهام
.\target\fast\smozy.exe --quit
```

## Features (English)

- Native Rust Windows 11 shell built directly on Win32 / DirectComposition / Direct2D / WinRT (no browser engine).
- Fixed-width animated pill rotating smoothly between **CPU/RAM/Disk capsule gauges**, **Next Prayer + progress bar**, **Network speed**, **Live Gold (24k/21k/18k) & FX rates** (cached locally), and **Weather**.
- Offline astronomical **Prayer Times** with Arab city presets and **Hijri Date**.
- Periodic upward-expanding **Dhikr** reminders with countdown bar.
- Inline **Media controls** (locked while playing) and interactive **Volume slider** (scroll-wheel scoped strictly to the volume bar).
- Sleek **Bluetooth quick card**, live keyboard language badge (`ع` / `en`), **Arabic UI (`ar.txt`)**, theme presets, and free drag-and-drop island reordering.

## Credits & Licence

**Smozy** is derived from and inspired by [Smooth](https://github.com/fursonek/smooth) by **Smooth contributors**, released under the **GNU GPL v3.0** ([LICENSE](LICENSE)).
Weather data by [Open-Meteo](https://open-meteo.com). FX & Gold spot feeds by `open.er-api.com` and `api.gold-api.com`.
