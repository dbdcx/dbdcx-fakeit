// The extension in a browser: it runs on the browser test host of the SDK, each instance in a Web Worker. The test
// context of the SDK calls only table functions, and this extension has only scalar functions, so the tests can load
// the extension and ask it for a plan, which it answers, but not evaluate its functions: tests/values.rs does that.

export default ({ run, assert }) => {
    describe('fakeit', () => {
        it('loads and answers the planner', async () => {
            const error = await run({ name: 'fakeit_name_full' }).then(
                () => 'no error',
                e => e.message,
            );
            assert(error.includes('no table function named "fakeit_name_full"'), error);
        });
    });
};
