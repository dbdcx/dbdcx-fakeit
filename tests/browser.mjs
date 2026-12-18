// The extension in a browser: it runs on the browser test host of the SDK, each instance in a Web Worker. The values
// are random, so the tests check what they look like; tests/values.rs checks every function and the formats of fakeit.

const ROWS = 200;

export default ({ scalar, assert, assertEqual }) => {
    // The results of a function without arguments for ROWS rows, as text
    const generate = async name => {
        const { results } = await scalar({ name, rows: Array.from({ length: ROWS }, () => []) });
        assertEqual(results.length, ROWS, `the rows of ${name}`);
        assert(
            results.every(value => value !== null && value !== ''),
            `${name} has an empty value`,
        );
        return results;
    };

    describe('fakeit', () => {
        it('generates names that differ from row to row', async () => {
            const names = await generate('fakeit_name_full');
            assert(new Set(names).size > ROWS / 2, `few different names: ${names.slice(0, 5)}`);
        });

        it('generates emails', async () => {
            for (const email of await generate('fakeit_contact_email')) {
                const [user, domain] = email.split('@');
                assert(user && domain?.includes('.') && email === email.toLowerCase(), email);
            }
        });

        it('generates different UUIDs', async () => {
            const uuids = await generate('fakeit_uuid_v4');
            assertEqual(new Set(uuids).size, ROWS, 'different UUIDs');
            for (const uuid of uuids) {
                assert(/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[0-9a-f]{4}-[0-9a-f]{12}$/.test(uuid), uuid);
            }
        });

        it('generates numbers in their ranges', async () => {
            for (const latitude of await generate('fakeit_address_latitude')) {
                assert(Math.abs(Number(latitude)) <= 90, latitude);
            }
            for (const code of await generate('fakeit_status_code_general')) {
                assert(/^\d+$/.test(code) && code >= 100 && code < 600, code);
            }
        });

        it('generates the parts of streets, user agents and beers', async () => {
            for (const number of await generate('fakeit_address_street_number')) {
                assert(/^\d{3,5}$/.test(number), number);
            }
            for (const token of await generate('fakeit_user_agent_random_platform')) {
                assert(/^(X11; Linux (i686|x86_64)|Macintosh; .+ Mac OS X 10_[5-8]_\d)$/.test(token), token);
            }
            for (const ibu of await generate('fakeit_beer_ibu')) {
                const [, value] = /^(\d+) IBU$/.exec(ibu) ?? [];
                assert(value >= 10 && value < 100, ibu);
            }
            // From 5 to 19, divided by 1.16
            for (const blg of await generate('fakeit_beer_blg')) {
                const value = Number(blg.replace(/°Blg$/, '')) * 1.1645343;
                assert(blg.endsWith('°Blg') && Math.abs(value - Math.round(value)) < 1e-4, blg);
                assert(value > 4.5 && value < 19.5, blg);
            }
            // The template of DuckDB's extension has no tags that fakeit knows
            assertEqual([...new Set(await generate('fakeit_generator_generate'))], [' '], 'the generated values');
        });

        it('generates both booleans', async () => {
            const booleans = [...new Set(await generate('fakeit_bool'))].sort();
            assertEqual(booleans, ['false', 'true'], 'the booleans');
        });

        it('keeps coordinates to the bounds of every row', async () => {
            // Integers bind as doubles; around 0, where fakeit keeps to the bounds
            const rows = Array.from({ length: ROWS }, (_, i) => [-(i % 50) - 1, (i % 50) + 1]);
            const { results } = await scalar({ name: 'fakeit_address_latitude_in_range', rows });
            assertEqual(results.length, ROWS, 'the rows');
            results.forEach((value, i) => {
                const [min, max] = rows[i];
                assert(min <= Number(value) && Number(value) <= max, `${value} from ${min} to ${max}`);
            });
        });

        it('gives NULL for NULL bounds', async () => {
            const rows = [
                [null, 20],
                [-20, null],
                [-20, 20],
            ];
            const { results } = await scalar({ name: 'fakeit_address_longitude_in_range', rows });
            assertEqual(results.slice(0, 2), [null, null], 'the coordinates of NULL bounds');
            assert(results[2] !== null && Math.abs(Number(results[2])) <= 20, results[2]);
        });

        it('rejects bounds that are not numbers', async () => {
            const error = await scalar({ name: 'fakeit_address_latitude_in_range', rows: [['10', 20]] }).then(
                () => 'no error',
                e => e.message,
            );
            assert(error.includes('min, is Utf8 and not Float64'), error);
        });
    });
};
