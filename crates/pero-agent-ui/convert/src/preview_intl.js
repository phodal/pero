// QuickJS has no Intl. Provide the formatting used by the English captures.
if (!globalThis.Intl) {
  const months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
  const pad = n => String(n).padStart(2, "0");
  globalThis.Intl = {
    NumberFormat: class {
      constructor(_locale, options = {}) {
        this.format = value => {
          let number = Number(value);
          let suffix = "";
          if (options.notation === "compact") {
            for (const [scale, unit] of [[1e12, "T"], [1e9, "B"], [1e6, "M"], [1e3, "K"]]) {
              if (Math.abs(number) >= scale) {
                number /= scale;
                suffix = unit;
                break;
              }
            }
          }
          if (options.style === "percent") {
            number *= 100;
            suffix = "%";
          }
          const currency = options.style === "currency" ? options.currency : null;
          const minimum = options.minimumFractionDigits ?? (currency && !suffix ? 2 : 0);
          const maximum = options.maximumFractionDigits ?? Math.max(minimum, suffix ? 1 : 3);
          let [whole, fraction = ""] = Math.abs(number).toFixed(Math.max(0, Math.min(20, maximum))).split(".");
          while (fraction.length > minimum && fraction.endsWith("0")) fraction = fraction.slice(0, -1);
          if (!suffix && options.useGrouping !== false) whole = whole.replace(/\B(?=(\d{3})+(?!\d))/g, ",");
          return (number < 0 ? "-" : "") + (currency === "USD" ? "$" : currency ? currency + " " : "") + whole + (fraction ? "." + fraction : "") + suffix;
        };
      }
    },
    DateTimeFormat: class {
      constructor(_locale, options = {}) {
        this.format = value => {
          const date = new Date(value);
          const parts = [];
          if (options.month) parts.push(options.month === "2-digit" ? pad(date.getUTCMonth() + 1) : options.month === "numeric" ? String(date.getUTCMonth() + 1) : months[date.getUTCMonth()]);
          if (options.day) parts.push(options.day === "2-digit" ? pad(date.getUTCDate()) : String(date.getUTCDate()));
          if (options.year) parts.push(String(date.getUTCFullYear()));
          if (options.hour || options.minute || options.second) {
            const hour = date.getUTCHours();
            const clock = [options.hour12 === false ? pad(hour) : String(hour % 12 || 12), pad(date.getUTCMinutes())];
            if (options.second) clock.push(pad(date.getUTCSeconds()));
            parts.push(clock.join(":") + (options.hour12 === false ? "" : hour >= 12 ? " PM" : " AM"));
          }
          return parts.length ? parts.join(" ") : date.toISOString();
        };
      }
    },
    ListFormat: class {
      constructor(_locale, options = {}) {
        this.format = values => {
          values = Array.from(values);
          const conjunction = options.type === "disjunction" ? " or " : " and ";
          return values.length < 2 ? values.join("") : values.length === 2 ?
            values.join(conjunction) : values.slice(0, -1).join(", ") + "," + conjunction + values.at(-1);
        };
      }
    },
    Segmenter: class {
      constructor(_locale, options = {}) { this.words = options.granularity === "word"; }
      *segment(input) {
        let index = 0;
        const parts = this.words ? (input.match(/[\p{L}\p{N}_]+|[^\p{L}\p{N}_]+/gu) || []) : input;
        for (const segment of parts) {
          yield {segment, index, input, isWordLike: /[\p{L}\p{N}_]/u.test(segment)};
          index += segment.length;
        }
      }
    },
  };
}
